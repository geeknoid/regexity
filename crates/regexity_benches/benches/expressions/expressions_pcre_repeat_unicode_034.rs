//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_034";
regexity::regex!(
    Native0,
    "\\$_SERVER\\s?\\[HTTP_.{1,30}\\]\\(\\$_SERVER\\s?\\[HTTP_",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\$_SERVER\\s?\\[HTTP_.{1,30}\\]\\(\\$_SERVER\\s?\\[HTTP_",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\$_GET\\s?\\[.{1,30}\\]\\(\\$_GET\\s?\\[",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\$_GET\\s?\\[.{1,30}\\]\\(\\$_GET\\s?\\[",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\$_POST\\s?\\[.{1,30}\\]\\(\\$_GET\\s?\\[",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\$_POST\\s?\\[.{1,30}\\]\\(\\$_GET\\s?\\[",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\$_REQUEST\\s?\\[.{1,30}\\]\\(\\$_REQUEST\\s?\\[",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\$_REQUEST\\s?\\[.{1,30}\\]\\(\\$_REQUEST\\s?\\[",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\$_POST\\s?\\[.{1,30}\\]\\(\\$_POST\\s?\\[",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\$_POST\\s?\\[.{1,30}\\]\\(\\$_POST\\s?\\[",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\$_GET\\s?\\[.{1,30}\\]\\(\\$_POST\\s?\\[",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\$_GET\\s?\\[.{1,30}\\]\\(\\$_POST\\s?\\[",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\(\\s?\\$_HEADERS\\s?[\\)\\[]", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\(\\s?\\$_HEADERS\\s?[\\)\\[]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "eval\\s?\\(\\s?(\"\\?>\".)?gzinflate\\s?\\(\\s?base64_decode\\s?\\(",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "eval\\s?\\(\\s?(\"\\?>\".)?gzinflate\\s?\\(\\s?base64_decode\\s?\\(",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "eval\\s?\\(\\s?(\"\\?>\".)?gzdecode\\s?\\(\\s?base64_decode\\s?\\(",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "eval\\s?\\(\\s?(\"\\?>\".)?gzdecode\\s?\\(\\s?base64_decode\\s?\\(",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "charset\\s?=\\s?['\"]?([a-z0-9-_]+)['\"]?",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "charset\\s?=\\s?['\"]?([a-z0-9-_]+)['\"]?",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "HTC Streaming Player [^\\/]{0,30}/[^\\/]{0,10}/ htc_([^/]{1,10}) /",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "HTC Streaming Player [^\\/]{0,30}/[^\\/]{0,10}/ htc_([^/]{1,10}) /",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "setting\\[\"AccountType\"\\]\\s?=\\s?3",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "setting\\[\"AccountType\"\\]\\s?=\\s?3",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "MAX_DATALEN\\s?=\\s?10240", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "MAX_DATALEN\\s?=\\s?10240", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\(\\s?\\$_REQUEST\\s?\\)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\(\\s?\\$_REQUEST\\s?\\)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "LISTEN_MAXCOUNT\\s?=\\s?80", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "LISTEN_MAXCOUNT\\s?=\\s?80", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\(\\s?\\$_GET\\s?\\)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\(\\s?\\$_GET\\s?\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "location\\.href\\s{0,20}=\\s{0,20}\"ms-msdt:",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "location\\.href\\s{0,20}=\\s{0,20}\"ms-msdt:",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\(\\s?\\$_POST\\s?\\)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\(\\s?\\$_POST\\s?\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "eval\\s?\\(\\s?pack\\s?\\(", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "eval\\s?\\(\\s?pack\\s?\\(", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "eval\\s?\\(\\s?base64_decode\\s?\\(",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "eval\\s?\\(\\s?base64_decode\\s?\\(",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "exit.{0,3}@exit.{0,3}new.{0,3}query.{0,3}rcz.{0,3}scz",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "exit.{0,3}@exit.{0,3}new.{0,3}query.{0,3}rcz.{0,3}scz",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "CFNetwork/.{0,100} Darwin/\\d", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "CFNetwork/.{0,100} Darwin/\\d", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "@\\$_GET\\s?\\[\\d\\]\\)\\.@\\$_\\(\\$_POST\\s?\\[\\d\\]\\)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "@\\$_GET\\s?\\[\\d\\]\\)\\.@\\$_\\(\\$_POST\\s?\\[\\d\\]\\)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "@\\$_POST\\s?\\[\\d\\]\\)\\.@\\$_\\(\\$_GET\\s?\\[\\d\\]\\)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "@\\$_POST\\s?\\[\\d\\]\\)\\.@\\$_\\(\\$_GET\\s?\\[\\d\\]\\)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "@\\$_GET\\s?\\[\\d\\]\\)\\.@\\$_\\(\\$_GET\\s?\\[\\d\\]\\)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "@\\$_GET\\s?\\[\\d\\]\\)\\.@\\$_\\(\\$_GET\\s?\\[\\d\\]\\)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "-v?(\\d[^-]+)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "-v?(\\d[^-]+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "_v?(\\d[^_]+)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "_v?(\\d[^_]+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}(Idea[Tp]ab)[ _]([^;/]{1,100});? Build",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}(Idea[Tp]ab)[ _]([^;/]{1,100});? Build",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "; {0,2}(ST\\d{4}.{0,200})Build/ST",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "; {0,2}(ST\\d{4}.{0,200})Build/ST", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "; {0,2}(H\\d{2}00\\+?) Build", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "; {0,2}(H\\d{2}00\\+?) Build", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "; {0,2}(Sony ?Ericsson ?)([^;/]{1,100}) Build",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "; {0,2}(Sony ?Ericsson ?)([^;/]{1,100}) Build",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "; {0,2}(00\\dZ) Build/", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "; {0,2}(00\\dZ) Build/", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6328usize,
        id: "08a17c93e6b8dbe6",
        pattern: "\\$_SERVER\\s?\\[HTTP_.{1,30}\\]\\(\\$_SERVER\\s?\\[HTTP_",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6323usize,
        id: "1453087dce83fe46",
        pattern: "\\$_GET\\s?\\[.{1,30}\\]\\(\\$_GET\\s?\\[",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6325usize,
        id: "1bf0d63eea32097c",
        pattern: "\\$_POST\\s?\\[.{1,30}\\]\\(\\$_GET\\s?\\[",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6327usize,
        id: "5402bdc1bf27ff5e",
        pattern: "\\$_REQUEST\\s?\\[.{1,30}\\]\\(\\$_REQUEST\\s?\\[",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6326usize,
        id: "6fcfb40c042c8ee4",
        pattern: "\\$_POST\\s?\\[.{1,30}\\]\\(\\$_POST\\s?\\[",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6324usize,
        id: "b9c68648fd7cb6c6",
        pattern: "\\$_GET\\s?\\[.{1,30}\\]\\(\\$_POST\\s?\\[",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6539usize,
        id: "dba6051b60dd6a68",
        pattern: "\\(\\s?\\$_HEADERS\\s?[\\)\\[]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 13245usize,
        id: "5869cf3e4e594d7e",
        pattern: "eval\\s?\\(\\s?(\"\\?>\".)?gzinflate\\s?\\(\\s?base64_decode\\s?\\(",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 13244usize,
        id: "db77f2b72215349d",
        pattern: "eval\\s?\\(\\s?(\"\\?>\".)?gzdecode\\s?\\(\\s?base64_decode\\s?\\(",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 13145usize,
        id: "7e6ffa73bc1a89ee",
        pattern: "charset\\s?=\\s?['\"]?([a-z0-9-_]+)['\"]?",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Http/Client/Response.php",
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
        index: 4872usize,
        id: "ffbc87a1695b3d9a",
        pattern: "HTC Streaming Player [^\\/]{0,30}/[^\\/]{0,10}/ htc_([^/]{1,10}) /",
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
        index: 13736usize,
        id: "25a33ea0ccc1b712",
        pattern: "setting\\[\"AccountType\"\\]\\s?=\\s?3",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4949usize,
        id: "57fec4d2c0c1710f",
        pattern: "MAX_DATALEN\\s?=\\s?10240",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_op_wocao.yar",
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
        index: 6541usize,
        id: "6b2b2aaee66a692c",
        pattern: "\\(\\s?\\$_REQUEST\\s?\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4930usize,
        id: "8316f40a4663484f",
        pattern: "LISTEN_MAXCOUNT\\s?=\\s?80",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_op_wocao.yar",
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
        index: 6538usize,
        id: "96edd9e3d7f9d5c7",
        pattern: "\\(\\s?\\$_GET\\s?\\)",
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
        index: 13525usize,
        id: "9970c1e3aef5d7fb",
        pattern: "location\\.href\\s{0,20}=\\s{0,20}\"ms-msdt:",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_doc_follina.yar",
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
        index: 6540usize,
        id: "da904567806701c1",
        pattern: "\\(\\s?\\$_POST\\s?\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 13248usize,
        id: "2bf5ddeaa8533d94",
        pattern: "eval\\s?\\(\\s?pack\\s?\\(",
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
        index: 13247usize,
        id: "abe039734cb3f453",
        pattern: "eval\\s?\\(\\s?base64_decode\\s?\\(",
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
        index: 13255usize,
        id: "d980b43e6a6474c5",
        pattern: "exit.{0,3}@exit.{0,3}new.{0,3}query.{0,3}rcz.{0,3}scz",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_Platinum.yar",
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
        index: 4689usize,
        id: "56167c5c161ccc36",
        pattern: "CFNetwork/.{0,100} Darwin/\\d",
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
        index: 4550usize,
        id: "04de7532bd0792ca",
        pattern: "@\\$_GET\\s?\\[\\d\\]\\)\\.@\\$_\\(\\$_POST\\s?\\[\\d\\]\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4552usize,
        id: "7d3082f4e26b26b8",
        pattern: "@\\$_POST\\s?\\[\\d\\]\\)\\.@\\$_\\(\\$_GET\\s?\\[\\d\\]\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4549usize,
        id: "d97e936869fa274a",
        pattern: "@\\$_GET\\s?\\[\\d\\]\\)\\.@\\$_\\(\\$_GET\\s?\\[\\d\\]\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 3409usize,
        id: "69a81c018a61da76",
        pattern: "-v?(\\d[^-]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
        index: 13028usize,
        id: "a7c934a02c3dab46",
        pattern: "_v?(\\d[^_]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
        index: 3974usize,
        id: "1287c7fb7d1980e7",
        pattern: "; {0,2}(Idea[Tp]ab)[ _]([^;/]{1,100});? Build",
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
        index: 4063usize,
        id: "ef8eeeb1fd0b90ac",
        pattern: "; {0,2}(ST\\d{4}.{0,200})Build/ST",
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
        index: 3945usize,
        id: "2e3d3385563fd963",
        pattern: "; {0,2}(H\\d{2}00\\+?) Build",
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
        index: 4068usize,
        id: "3232f3bfbf1a55f7",
        pattern: "; {0,2}(Sony ?Ericsson ?)([^;/]{1,100}) Build",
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
        index: 3807usize,
        id: "ffda760c2ae3b06c",
        pattern: "; {0,2}(00\\dZ) Build/",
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
    fn setup_rust_08a17c93e6b8dbe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08A17C93E6B8DBE6,
        GROUP_NAME,
        "count_rust_server_s_http_1_08a17c93e6b8dbe6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08a17c93e6b8dbe6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08a17c93e6b8dbe6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08a17c93e6b8dbe6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08a17c93e6b8dbe6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08a17c93e6b8dbe6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08a17c93e6b8dbe6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08a17c93e6b8dbe6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08a17c93e6b8dbe6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08a17c93e6b8dbe6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08a17c93e6b8dbe6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08a17c93e6b8dbe6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08a17c93e6b8dbe6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08a17c93e6b8dbe6)]
    fn rust_08a17c93e6b8dbe6(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08a17c93e6b8dbe6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08a17c93e6b8dbe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08A17C93E6B8DBE6,
        GROUP_NAME,
        "count_rust_server_s_http_1_08a17c93e6b8dbe6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08a17c93e6b8dbe6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08a17c93e6b8dbe6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08a17c93e6b8dbe6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08a17c93e6b8dbe6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08a17c93e6b8dbe6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08a17c93e6b8dbe6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08a17c93e6b8dbe6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08a17c93e6b8dbe6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08a17c93e6b8dbe6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08a17c93e6b8dbe6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08a17c93e6b8dbe6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08a17c93e6b8dbe6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08a17c93e6b8dbe6)]
    fn reference_08a17c93e6b8dbe6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08a17c93e6b8dbe6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1453087dce83fe46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1453087DCE83FE46,
        GROUP_NAME,
        "count_rust_get_s_1_30_1453087dce83fe46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1453087dce83fe46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1453087dce83fe46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1453087dce83fe46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1453087dce83fe46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1453087dce83fe46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1453087dce83fe46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1453087dce83fe46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1453087dce83fe46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1453087dce83fe46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1453087dce83fe46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1453087dce83fe46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1453087dce83fe46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1453087dce83fe46)]
    fn rust_1453087dce83fe46(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1453087dce83fe46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1453087dce83fe46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1453087DCE83FE46,
        GROUP_NAME,
        "count_rust_get_s_1_30_1453087dce83fe46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1453087dce83fe46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1453087dce83fe46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1453087dce83fe46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1453087dce83fe46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1453087dce83fe46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1453087dce83fe46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1453087dce83fe46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1453087dce83fe46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1453087dce83fe46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1453087dce83fe46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1453087dce83fe46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1453087dce83fe46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1453087dce83fe46)]
    fn reference_1453087dce83fe46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1453087dce83fe46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bf0d63eea32097c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BF0D63EEA32097C,
        GROUP_NAME,
        "count_rust_post_s_1_30_1bf0d63eea32097c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1bf0d63eea32097c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bf0d63eea32097c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bf0d63eea32097c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bf0d63eea32097c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bf0d63eea32097c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bf0d63eea32097c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bf0d63eea32097c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bf0d63eea32097c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bf0d63eea32097c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bf0d63eea32097c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bf0d63eea32097c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bf0d63eea32097c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bf0d63eea32097c)]
    fn rust_1bf0d63eea32097c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bf0d63eea32097c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bf0d63eea32097c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BF0D63EEA32097C,
        GROUP_NAME,
        "count_rust_post_s_1_30_1bf0d63eea32097c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bf0d63eea32097c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bf0d63eea32097c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bf0d63eea32097c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bf0d63eea32097c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bf0d63eea32097c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bf0d63eea32097c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bf0d63eea32097c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bf0d63eea32097c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bf0d63eea32097c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bf0d63eea32097c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bf0d63eea32097c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bf0d63eea32097c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bf0d63eea32097c)]
    fn reference_1bf0d63eea32097c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bf0d63eea32097c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5402bdc1bf27ff5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5402BDC1BF27FF5E,
        GROUP_NAME,
        "count_rust_request_s_1_30_5402bdc1bf27ff5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5402bdc1bf27ff5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5402bdc1bf27ff5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5402bdc1bf27ff5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5402bdc1bf27ff5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5402bdc1bf27ff5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5402bdc1bf27ff5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5402bdc1bf27ff5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5402bdc1bf27ff5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5402bdc1bf27ff5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5402bdc1bf27ff5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5402bdc1bf27ff5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5402bdc1bf27ff5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5402bdc1bf27ff5e)]
    fn rust_5402bdc1bf27ff5e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5402bdc1bf27ff5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5402bdc1bf27ff5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5402BDC1BF27FF5E,
        GROUP_NAME,
        "count_rust_request_s_1_30_5402bdc1bf27ff5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5402bdc1bf27ff5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5402bdc1bf27ff5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5402bdc1bf27ff5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5402bdc1bf27ff5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5402bdc1bf27ff5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5402bdc1bf27ff5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5402bdc1bf27ff5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5402bdc1bf27ff5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5402bdc1bf27ff5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5402bdc1bf27ff5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5402bdc1bf27ff5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5402bdc1bf27ff5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5402bdc1bf27ff5e)]
    fn reference_5402bdc1bf27ff5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5402bdc1bf27ff5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fcfb40c042c8ee4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FCFB40C042C8EE4,
        GROUP_NAME,
        "count_rust_post_s_1_30_6fcfb40c042c8ee4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fcfb40c042c8ee4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fcfb40c042c8ee4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fcfb40c042c8ee4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fcfb40c042c8ee4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fcfb40c042c8ee4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fcfb40c042c8ee4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fcfb40c042c8ee4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fcfb40c042c8ee4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fcfb40c042c8ee4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fcfb40c042c8ee4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fcfb40c042c8ee4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fcfb40c042c8ee4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fcfb40c042c8ee4)]
    fn rust_6fcfb40c042c8ee4(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fcfb40c042c8ee4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fcfb40c042c8ee4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FCFB40C042C8EE4,
        GROUP_NAME,
        "count_rust_post_s_1_30_6fcfb40c042c8ee4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fcfb40c042c8ee4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fcfb40c042c8ee4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fcfb40c042c8ee4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fcfb40c042c8ee4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fcfb40c042c8ee4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fcfb40c042c8ee4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fcfb40c042c8ee4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fcfb40c042c8ee4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fcfb40c042c8ee4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fcfb40c042c8ee4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fcfb40c042c8ee4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fcfb40c042c8ee4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fcfb40c042c8ee4)]
    fn reference_6fcfb40c042c8ee4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fcfb40c042c8ee4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9c68648fd7cb6c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9C68648FD7CB6C6,
        GROUP_NAME,
        "count_rust_get_s_1_30_b9c68648fd7cb6c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9c68648fd7cb6c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9c68648fd7cb6c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9c68648fd7cb6c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9c68648fd7cb6c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9c68648fd7cb6c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9c68648fd7cb6c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9c68648fd7cb6c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9c68648fd7cb6c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9c68648fd7cb6c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9c68648fd7cb6c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9c68648fd7cb6c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9c68648fd7cb6c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9c68648fd7cb6c6)]
    fn rust_b9c68648fd7cb6c6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9c68648fd7cb6c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9c68648fd7cb6c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9C68648FD7CB6C6,
        GROUP_NAME,
        "count_rust_get_s_1_30_b9c68648fd7cb6c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9c68648fd7cb6c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9c68648fd7cb6c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9c68648fd7cb6c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9c68648fd7cb6c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9c68648fd7cb6c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9c68648fd7cb6c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9c68648fd7cb6c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9c68648fd7cb6c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9c68648fd7cb6c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9c68648fd7cb6c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9c68648fd7cb6c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9c68648fd7cb6c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9c68648fd7cb6c6)]
    fn reference_b9c68648fd7cb6c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9c68648fd7cb6c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dba6051b60dd6a68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBA6051B60DD6A68,
        GROUP_NAME,
        "count_rust_s_headers_s_dba6051b60dd6a68"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dba6051b60dd6a68)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dba6051b60dd6a68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dba6051b60dd6a68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dba6051b60dd6a68)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dba6051b60dd6a68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dba6051b60dd6a68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dba6051b60dd6a68)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dba6051b60dd6a68)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dba6051b60dd6a68)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dba6051b60dd6a68)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dba6051b60dd6a68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dba6051b60dd6a68)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dba6051b60dd6a68)]
    fn rust_dba6051b60dd6a68(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dba6051b60dd6a68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dba6051b60dd6a68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBA6051B60DD6A68,
        GROUP_NAME,
        "count_rust_s_headers_s_dba6051b60dd6a68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dba6051b60dd6a68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dba6051b60dd6a68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dba6051b60dd6a68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dba6051b60dd6a68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dba6051b60dd6a68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dba6051b60dd6a68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dba6051b60dd6a68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dba6051b60dd6a68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dba6051b60dd6a68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dba6051b60dd6a68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dba6051b60dd6a68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dba6051b60dd6a68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dba6051b60dd6a68)]
    fn reference_dba6051b60dd6a68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dba6051b60dd6a68"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5869cf3e4e594d7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5869CF3E4E594D7E,
        GROUP_NAME,
        "count_pcre_eval_s_s_gzinflate_5869cf3e4e594d7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5869cf3e4e594d7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5869cf3e4e594d7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5869cf3e4e594d7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5869cf3e4e594d7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5869cf3e4e594d7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5869cf3e4e594d7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5869cf3e4e594d7e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5869cf3e4e594d7e)]
    #[bench::space_run(args = (8usize), setup = setup_native_5869cf3e4e594d7e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5869cf3e4e594d7e)]
    #[bench::alternating(args = (10usize), setup = setup_native_5869cf3e4e594d7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5869cf3e4e594d7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5869cf3e4e594d7e)]
    fn native_5869cf3e4e594d7e(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5869cf3e4e594d7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5869cf3e4e594d7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5869CF3E4E594D7E,
        GROUP_NAME,
        "count_rust_eval_s_s_gzinflate_5869cf3e4e594d7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5869cf3e4e594d7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5869cf3e4e594d7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5869cf3e4e594d7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5869cf3e4e594d7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5869cf3e4e594d7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5869cf3e4e594d7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5869cf3e4e594d7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5869cf3e4e594d7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5869cf3e4e594d7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5869cf3e4e594d7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5869cf3e4e594d7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5869cf3e4e594d7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5869cf3e4e594d7e)]
    fn rust_5869cf3e4e594d7e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5869cf3e4e594d7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5869cf3e4e594d7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5869CF3E4E594D7E,
        GROUP_NAME,
        "count_rust_eval_s_s_gzinflate_5869cf3e4e594d7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5869cf3e4e594d7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5869cf3e4e594d7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5869cf3e4e594d7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5869cf3e4e594d7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5869cf3e4e594d7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5869cf3e4e594d7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5869cf3e4e594d7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5869cf3e4e594d7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5869cf3e4e594d7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5869cf3e4e594d7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5869cf3e4e594d7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5869cf3e4e594d7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5869cf3e4e594d7e)]
    fn reference_5869cf3e4e594d7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5869cf3e4e594d7e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db77f2b72215349d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB77F2B72215349D,
        GROUP_NAME,
        "count_pcre_eval_s_s_gzdecode_db77f2b72215349d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db77f2b72215349d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db77f2b72215349d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db77f2b72215349d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db77f2b72215349d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db77f2b72215349d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db77f2b72215349d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db77f2b72215349d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db77f2b72215349d)]
    #[bench::space_run(args = (8usize), setup = setup_native_db77f2b72215349d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db77f2b72215349d)]
    #[bench::alternating(args = (10usize), setup = setup_native_db77f2b72215349d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db77f2b72215349d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db77f2b72215349d)]
    fn native_db77f2b72215349d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db77f2b72215349d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db77f2b72215349d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB77F2B72215349D,
        GROUP_NAME,
        "count_rust_eval_s_s_gzdecode_db77f2b72215349d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db77f2b72215349d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db77f2b72215349d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db77f2b72215349d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db77f2b72215349d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db77f2b72215349d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db77f2b72215349d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db77f2b72215349d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db77f2b72215349d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db77f2b72215349d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db77f2b72215349d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db77f2b72215349d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db77f2b72215349d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db77f2b72215349d)]
    fn rust_db77f2b72215349d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db77f2b72215349d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db77f2b72215349d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB77F2B72215349D,
        GROUP_NAME,
        "count_rust_eval_s_s_gzdecode_db77f2b72215349d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db77f2b72215349d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db77f2b72215349d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db77f2b72215349d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db77f2b72215349d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db77f2b72215349d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db77f2b72215349d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db77f2b72215349d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db77f2b72215349d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db77f2b72215349d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db77f2b72215349d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db77f2b72215349d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db77f2b72215349d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db77f2b72215349d)]
    fn reference_db77f2b72215349d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db77f2b72215349d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e6ffa73bc1a89ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E6FFA73BC1A89EE,
        GROUP_NAME,
        "count_rust_charset_s_s_a_7e6ffa73bc1a89ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e6ffa73bc1a89ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e6ffa73bc1a89ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e6ffa73bc1a89ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e6ffa73bc1a89ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e6ffa73bc1a89ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e6ffa73bc1a89ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e6ffa73bc1a89ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e6ffa73bc1a89ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e6ffa73bc1a89ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e6ffa73bc1a89ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e6ffa73bc1a89ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e6ffa73bc1a89ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e6ffa73bc1a89ee)]
    fn rust_7e6ffa73bc1a89ee(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e6ffa73bc1a89ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e6ffa73bc1a89ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E6FFA73BC1A89EE,
        GROUP_NAME,
        "count_rust_charset_s_s_a_7e6ffa73bc1a89ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e6ffa73bc1a89ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e6ffa73bc1a89ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e6ffa73bc1a89ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e6ffa73bc1a89ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e6ffa73bc1a89ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e6ffa73bc1a89ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e6ffa73bc1a89ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e6ffa73bc1a89ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e6ffa73bc1a89ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e6ffa73bc1a89ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e6ffa73bc1a89ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e6ffa73bc1a89ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e6ffa73bc1a89ee)]
    fn reference_7e6ffa73bc1a89ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e6ffa73bc1a89ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ffbc87a1695b3d9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFBC87A1695B3D9A,
        GROUP_NAME,
        "count_pcre_htc_streaming_player_0_ffbc87a1695b3d9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ffbc87a1695b3d9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffbc87a1695b3d9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffbc87a1695b3d9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffbc87a1695b3d9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffbc87a1695b3d9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffbc87a1695b3d9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffbc87a1695b3d9a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffbc87a1695b3d9a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffbc87a1695b3d9a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffbc87a1695b3d9a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffbc87a1695b3d9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffbc87a1695b3d9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffbc87a1695b3d9a)]
    fn native_ffbc87a1695b3d9a(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffbc87a1695b3d9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffbc87a1695b3d9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFBC87A1695B3D9A,
        GROUP_NAME,
        "count_rust_htc_streaming_player_0_ffbc87a1695b3d9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffbc87a1695b3d9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffbc87a1695b3d9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffbc87a1695b3d9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffbc87a1695b3d9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffbc87a1695b3d9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffbc87a1695b3d9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffbc87a1695b3d9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffbc87a1695b3d9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffbc87a1695b3d9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffbc87a1695b3d9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffbc87a1695b3d9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffbc87a1695b3d9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffbc87a1695b3d9a)]
    fn rust_ffbc87a1695b3d9a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffbc87a1695b3d9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffbc87a1695b3d9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFBC87A1695B3D9A,
        GROUP_NAME,
        "count_rust_htc_streaming_player_0_ffbc87a1695b3d9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffbc87a1695b3d9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffbc87a1695b3d9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffbc87a1695b3d9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffbc87a1695b3d9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffbc87a1695b3d9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffbc87a1695b3d9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffbc87a1695b3d9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffbc87a1695b3d9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffbc87a1695b3d9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffbc87a1695b3d9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffbc87a1695b3d9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffbc87a1695b3d9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffbc87a1695b3d9a)]
    fn reference_ffbc87a1695b3d9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffbc87a1695b3d9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25a33ea0ccc1b712(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25A33EA0CCC1B712,
        GROUP_NAME,
        "count_rust_setting_accounttype_s_s_25a33ea0ccc1b712"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25a33ea0ccc1b712)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25a33ea0ccc1b712)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25a33ea0ccc1b712)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25a33ea0ccc1b712)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25a33ea0ccc1b712)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25a33ea0ccc1b712)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25a33ea0ccc1b712)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25a33ea0ccc1b712)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25a33ea0ccc1b712)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25a33ea0ccc1b712)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25a33ea0ccc1b712)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25a33ea0ccc1b712)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25a33ea0ccc1b712)]
    fn rust_25a33ea0ccc1b712(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25a33ea0ccc1b712"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25a33ea0ccc1b712(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25A33EA0CCC1B712,
        GROUP_NAME,
        "count_rust_setting_accounttype_s_s_25a33ea0ccc1b712"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25a33ea0ccc1b712)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25a33ea0ccc1b712)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25a33ea0ccc1b712)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25a33ea0ccc1b712)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25a33ea0ccc1b712)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25a33ea0ccc1b712)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25a33ea0ccc1b712)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25a33ea0ccc1b712)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25a33ea0ccc1b712)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25a33ea0ccc1b712)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25a33ea0ccc1b712)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25a33ea0ccc1b712)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25a33ea0ccc1b712)]
    fn reference_25a33ea0ccc1b712(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25a33ea0ccc1b712"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57fec4d2c0c1710f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57FEC4D2C0C1710F,
        GROUP_NAME,
        "count_rust_max_datalen_s_s_57fec4d2c0c1710f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57fec4d2c0c1710f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57fec4d2c0c1710f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57fec4d2c0c1710f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57fec4d2c0c1710f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57fec4d2c0c1710f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57fec4d2c0c1710f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57fec4d2c0c1710f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57fec4d2c0c1710f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57fec4d2c0c1710f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57fec4d2c0c1710f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57fec4d2c0c1710f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57fec4d2c0c1710f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57fec4d2c0c1710f)]
    fn rust_57fec4d2c0c1710f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57fec4d2c0c1710f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57fec4d2c0c1710f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57FEC4D2C0C1710F,
        GROUP_NAME,
        "count_rust_max_datalen_s_s_57fec4d2c0c1710f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57fec4d2c0c1710f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57fec4d2c0c1710f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57fec4d2c0c1710f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57fec4d2c0c1710f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57fec4d2c0c1710f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57fec4d2c0c1710f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57fec4d2c0c1710f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57fec4d2c0c1710f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57fec4d2c0c1710f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57fec4d2c0c1710f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57fec4d2c0c1710f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57fec4d2c0c1710f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57fec4d2c0c1710f)]
    fn reference_57fec4d2c0c1710f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57fec4d2c0c1710f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b2b2aaee66a692c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B2B2AAEE66A692C,
        GROUP_NAME,
        "count_rust_s_request_s_6b2b2aaee66a692c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b2b2aaee66a692c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b2b2aaee66a692c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b2b2aaee66a692c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b2b2aaee66a692c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b2b2aaee66a692c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b2b2aaee66a692c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b2b2aaee66a692c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b2b2aaee66a692c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b2b2aaee66a692c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b2b2aaee66a692c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b2b2aaee66a692c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b2b2aaee66a692c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b2b2aaee66a692c)]
    fn rust_6b2b2aaee66a692c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b2b2aaee66a692c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b2b2aaee66a692c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B2B2AAEE66A692C,
        GROUP_NAME,
        "count_rust_s_request_s_6b2b2aaee66a692c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b2b2aaee66a692c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b2b2aaee66a692c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b2b2aaee66a692c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b2b2aaee66a692c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b2b2aaee66a692c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b2b2aaee66a692c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b2b2aaee66a692c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b2b2aaee66a692c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b2b2aaee66a692c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b2b2aaee66a692c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b2b2aaee66a692c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b2b2aaee66a692c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b2b2aaee66a692c)]
    fn reference_6b2b2aaee66a692c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b2b2aaee66a692c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8316f40a4663484f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8316F40A4663484F,
        GROUP_NAME,
        "count_rust_listen_maxcount_s_s_8316f40a4663484f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8316f40a4663484f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8316f40a4663484f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8316f40a4663484f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8316f40a4663484f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8316f40a4663484f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8316f40a4663484f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8316f40a4663484f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8316f40a4663484f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8316f40a4663484f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8316f40a4663484f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8316f40a4663484f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8316f40a4663484f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8316f40a4663484f)]
    fn rust_8316f40a4663484f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8316f40a4663484f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8316f40a4663484f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8316F40A4663484F,
        GROUP_NAME,
        "count_rust_listen_maxcount_s_s_8316f40a4663484f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8316f40a4663484f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8316f40a4663484f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8316f40a4663484f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8316f40a4663484f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8316f40a4663484f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8316f40a4663484f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8316f40a4663484f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8316f40a4663484f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8316f40a4663484f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8316f40a4663484f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8316f40a4663484f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8316f40a4663484f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8316f40a4663484f)]
    fn reference_8316f40a4663484f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8316f40a4663484f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96edd9e3d7f9d5c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96EDD9E3D7F9D5C7,
        GROUP_NAME,
        "count_rust_s_get_s_96edd9e3d7f9d5c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96edd9e3d7f9d5c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96edd9e3d7f9d5c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96edd9e3d7f9d5c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96edd9e3d7f9d5c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96edd9e3d7f9d5c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96edd9e3d7f9d5c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96edd9e3d7f9d5c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96edd9e3d7f9d5c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96edd9e3d7f9d5c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96edd9e3d7f9d5c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96edd9e3d7f9d5c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96edd9e3d7f9d5c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96edd9e3d7f9d5c7)]
    fn rust_96edd9e3d7f9d5c7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96edd9e3d7f9d5c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96edd9e3d7f9d5c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96EDD9E3D7F9D5C7,
        GROUP_NAME,
        "count_rust_s_get_s_96edd9e3d7f9d5c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96edd9e3d7f9d5c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96edd9e3d7f9d5c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96edd9e3d7f9d5c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96edd9e3d7f9d5c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96edd9e3d7f9d5c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96edd9e3d7f9d5c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96edd9e3d7f9d5c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96edd9e3d7f9d5c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96edd9e3d7f9d5c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96edd9e3d7f9d5c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96edd9e3d7f9d5c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96edd9e3d7f9d5c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96edd9e3d7f9d5c7)]
    fn reference_96edd9e3d7f9d5c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96edd9e3d7f9d5c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9970c1e3aef5d7fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9970C1E3AEF5D7FB,
        GROUP_NAME,
        "count_rust_location_href_s_0_9970c1e3aef5d7fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9970c1e3aef5d7fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9970c1e3aef5d7fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9970c1e3aef5d7fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9970c1e3aef5d7fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9970c1e3aef5d7fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9970c1e3aef5d7fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9970c1e3aef5d7fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9970c1e3aef5d7fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9970c1e3aef5d7fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9970c1e3aef5d7fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9970c1e3aef5d7fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9970c1e3aef5d7fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9970c1e3aef5d7fb)]
    fn rust_9970c1e3aef5d7fb(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9970c1e3aef5d7fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9970c1e3aef5d7fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9970C1E3AEF5D7FB,
        GROUP_NAME,
        "count_rust_location_href_s_0_9970c1e3aef5d7fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9970c1e3aef5d7fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9970c1e3aef5d7fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9970c1e3aef5d7fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9970c1e3aef5d7fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9970c1e3aef5d7fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9970c1e3aef5d7fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9970c1e3aef5d7fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9970c1e3aef5d7fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9970c1e3aef5d7fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9970c1e3aef5d7fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9970c1e3aef5d7fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9970c1e3aef5d7fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9970c1e3aef5d7fb)]
    fn reference_9970c1e3aef5d7fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9970c1e3aef5d7fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da904567806701c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA904567806701C1,
        GROUP_NAME,
        "count_rust_s_post_s_da904567806701c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da904567806701c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da904567806701c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da904567806701c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da904567806701c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da904567806701c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da904567806701c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da904567806701c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da904567806701c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da904567806701c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da904567806701c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da904567806701c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da904567806701c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da904567806701c1)]
    fn rust_da904567806701c1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da904567806701c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da904567806701c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA904567806701C1,
        GROUP_NAME,
        "count_rust_s_post_s_da904567806701c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da904567806701c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da904567806701c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da904567806701c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da904567806701c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da904567806701c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da904567806701c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da904567806701c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da904567806701c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da904567806701c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da904567806701c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da904567806701c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da904567806701c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da904567806701c1)]
    fn reference_da904567806701c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da904567806701c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bf5ddeaa8533d94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BF5DDEAA8533D94,
        GROUP_NAME,
        "count_rust_eval_s_s_pack_2bf5ddeaa8533d94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bf5ddeaa8533d94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bf5ddeaa8533d94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bf5ddeaa8533d94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bf5ddeaa8533d94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bf5ddeaa8533d94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bf5ddeaa8533d94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bf5ddeaa8533d94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bf5ddeaa8533d94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bf5ddeaa8533d94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bf5ddeaa8533d94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bf5ddeaa8533d94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bf5ddeaa8533d94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bf5ddeaa8533d94)]
    fn rust_2bf5ddeaa8533d94(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bf5ddeaa8533d94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bf5ddeaa8533d94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BF5DDEAA8533D94,
        GROUP_NAME,
        "count_rust_eval_s_s_pack_2bf5ddeaa8533d94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bf5ddeaa8533d94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bf5ddeaa8533d94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bf5ddeaa8533d94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bf5ddeaa8533d94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bf5ddeaa8533d94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bf5ddeaa8533d94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bf5ddeaa8533d94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bf5ddeaa8533d94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bf5ddeaa8533d94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bf5ddeaa8533d94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bf5ddeaa8533d94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bf5ddeaa8533d94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bf5ddeaa8533d94)]
    fn reference_2bf5ddeaa8533d94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bf5ddeaa8533d94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abe039734cb3f453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABE039734CB3F453,
        GROUP_NAME,
        "count_rust_eval_s_s_base64_abe039734cb3f453"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abe039734cb3f453)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abe039734cb3f453)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abe039734cb3f453)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abe039734cb3f453)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abe039734cb3f453)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abe039734cb3f453)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abe039734cb3f453)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abe039734cb3f453)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abe039734cb3f453)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abe039734cb3f453)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abe039734cb3f453)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abe039734cb3f453)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abe039734cb3f453)]
    fn rust_abe039734cb3f453(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abe039734cb3f453"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abe039734cb3f453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABE039734CB3F453,
        GROUP_NAME,
        "count_rust_eval_s_s_base64_abe039734cb3f453"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abe039734cb3f453)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abe039734cb3f453)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abe039734cb3f453)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abe039734cb3f453)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abe039734cb3f453)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abe039734cb3f453)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abe039734cb3f453)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abe039734cb3f453)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abe039734cb3f453)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abe039734cb3f453)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abe039734cb3f453)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abe039734cb3f453)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abe039734cb3f453)]
    fn reference_abe039734cb3f453(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abe039734cb3f453"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d980b43e6a6474c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D980B43E6A6474C5,
        GROUP_NAME,
        "count_rust_exit_0_3_exit_d980b43e6a6474c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d980b43e6a6474c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d980b43e6a6474c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d980b43e6a6474c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d980b43e6a6474c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d980b43e6a6474c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d980b43e6a6474c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d980b43e6a6474c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d980b43e6a6474c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d980b43e6a6474c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d980b43e6a6474c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d980b43e6a6474c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d980b43e6a6474c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d980b43e6a6474c5)]
    fn rust_d980b43e6a6474c5(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d980b43e6a6474c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d980b43e6a6474c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D980B43E6A6474C5,
        GROUP_NAME,
        "count_rust_exit_0_3_exit_d980b43e6a6474c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d980b43e6a6474c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d980b43e6a6474c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d980b43e6a6474c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d980b43e6a6474c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d980b43e6a6474c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d980b43e6a6474c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d980b43e6a6474c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d980b43e6a6474c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d980b43e6a6474c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d980b43e6a6474c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d980b43e6a6474c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d980b43e6a6474c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d980b43e6a6474c5)]
    fn reference_d980b43e6a6474c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d980b43e6a6474c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56167c5c161ccc36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56167C5C161CCC36,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_56167c5c161ccc36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56167c5c161ccc36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56167c5c161ccc36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56167c5c161ccc36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56167c5c161ccc36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56167c5c161ccc36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56167c5c161ccc36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56167c5c161ccc36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56167c5c161ccc36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56167c5c161ccc36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56167c5c161ccc36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56167c5c161ccc36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56167c5c161ccc36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56167c5c161ccc36)]
    fn rust_56167c5c161ccc36(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56167c5c161ccc36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56167c5c161ccc36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56167C5C161CCC36,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_56167c5c161ccc36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56167c5c161ccc36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56167c5c161ccc36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56167c5c161ccc36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56167c5c161ccc36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56167c5c161ccc36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56167c5c161ccc36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56167c5c161ccc36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56167c5c161ccc36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56167c5c161ccc36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56167c5c161ccc36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56167c5c161ccc36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56167c5c161ccc36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56167c5c161ccc36)]
    fn reference_56167c5c161ccc36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56167c5c161ccc36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04de7532bd0792ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04DE7532BD0792CA,
        GROUP_NAME,
        "count_rust_get_s_d_post_04de7532bd0792ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04de7532bd0792ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04de7532bd0792ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04de7532bd0792ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04de7532bd0792ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04de7532bd0792ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04de7532bd0792ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04de7532bd0792ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04de7532bd0792ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04de7532bd0792ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04de7532bd0792ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04de7532bd0792ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04de7532bd0792ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04de7532bd0792ca)]
    fn rust_04de7532bd0792ca(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04de7532bd0792ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04de7532bd0792ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04DE7532BD0792CA,
        GROUP_NAME,
        "count_rust_get_s_d_post_04de7532bd0792ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04de7532bd0792ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04de7532bd0792ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04de7532bd0792ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04de7532bd0792ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04de7532bd0792ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04de7532bd0792ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04de7532bd0792ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04de7532bd0792ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04de7532bd0792ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04de7532bd0792ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04de7532bd0792ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04de7532bd0792ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04de7532bd0792ca)]
    fn reference_04de7532bd0792ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04de7532bd0792ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d3082f4e26b26b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D3082F4E26B26B8,
        GROUP_NAME,
        "count_rust_post_s_d_get_7d3082f4e26b26b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d3082f4e26b26b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d3082f4e26b26b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d3082f4e26b26b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d3082f4e26b26b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d3082f4e26b26b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d3082f4e26b26b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d3082f4e26b26b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d3082f4e26b26b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d3082f4e26b26b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d3082f4e26b26b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d3082f4e26b26b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d3082f4e26b26b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d3082f4e26b26b8)]
    fn rust_7d3082f4e26b26b8(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d3082f4e26b26b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d3082f4e26b26b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D3082F4E26B26B8,
        GROUP_NAME,
        "count_rust_post_s_d_get_7d3082f4e26b26b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d3082f4e26b26b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d3082f4e26b26b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d3082f4e26b26b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d3082f4e26b26b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d3082f4e26b26b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d3082f4e26b26b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d3082f4e26b26b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d3082f4e26b26b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d3082f4e26b26b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d3082f4e26b26b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d3082f4e26b26b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d3082f4e26b26b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d3082f4e26b26b8)]
    fn reference_7d3082f4e26b26b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d3082f4e26b26b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d97e936869fa274a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D97E936869FA274A,
        GROUP_NAME,
        "count_rust_get_s_d_get_d97e936869fa274a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d97e936869fa274a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d97e936869fa274a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d97e936869fa274a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d97e936869fa274a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d97e936869fa274a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d97e936869fa274a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d97e936869fa274a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d97e936869fa274a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d97e936869fa274a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d97e936869fa274a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d97e936869fa274a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d97e936869fa274a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d97e936869fa274a)]
    fn rust_d97e936869fa274a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d97e936869fa274a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d97e936869fa274a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D97E936869FA274A,
        GROUP_NAME,
        "count_rust_get_s_d_get_d97e936869fa274a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d97e936869fa274a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d97e936869fa274a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d97e936869fa274a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d97e936869fa274a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d97e936869fa274a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d97e936869fa274a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d97e936869fa274a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d97e936869fa274a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d97e936869fa274a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d97e936869fa274a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d97e936869fa274a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d97e936869fa274a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d97e936869fa274a)]
    fn reference_d97e936869fa274a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d97e936869fa274a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69a81c018a61da76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_69A81C018A61DA76, GROUP_NAME, "count_pcre_v_d_69a81c018a61da76")]
    #[bench::empty(args = (0usize), setup = setup_native_69a81c018a61da76)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69a81c018a61da76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69a81c018a61da76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69a81c018a61da76)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69a81c018a61da76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69a81c018a61da76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69a81c018a61da76)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69a81c018a61da76)]
    #[bench::space_run(args = (8usize), setup = setup_native_69a81c018a61da76)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69a81c018a61da76)]
    #[bench::alternating(args = (10usize), setup = setup_native_69a81c018a61da76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69a81c018a61da76)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69a81c018a61da76)]
    fn native_69a81c018a61da76(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69a81c018a61da76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69a81c018a61da76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_69A81C018A61DA76, GROUP_NAME, "count_rust_v_d_69a81c018a61da76")]
    #[bench::empty(args = (0usize), setup = setup_rust_69a81c018a61da76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69a81c018a61da76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69a81c018a61da76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69a81c018a61da76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69a81c018a61da76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69a81c018a61da76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69a81c018a61da76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69a81c018a61da76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69a81c018a61da76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69a81c018a61da76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69a81c018a61da76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69a81c018a61da76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69a81c018a61da76)]
    fn rust_69a81c018a61da76(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69a81c018a61da76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69a81c018a61da76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69A81C018A61DA76,
        GROUP_NAME,
        "count_rust_v_d_69a81c018a61da76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69a81c018a61da76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69a81c018a61da76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69a81c018a61da76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69a81c018a61da76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69a81c018a61da76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69a81c018a61da76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69a81c018a61da76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69a81c018a61da76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69a81c018a61da76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69a81c018a61da76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69a81c018a61da76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69a81c018a61da76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69a81c018a61da76)]
    fn reference_69a81c018a61da76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69a81c018a61da76"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7c934a02c3dab46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A7C934A02C3DAB46, GROUP_NAME, "count_pcre_v_d_a7c934a02c3dab46")]
    #[bench::empty(args = (0usize), setup = setup_native_a7c934a02c3dab46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7c934a02c3dab46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7c934a02c3dab46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7c934a02c3dab46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7c934a02c3dab46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7c934a02c3dab46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7c934a02c3dab46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7c934a02c3dab46)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7c934a02c3dab46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7c934a02c3dab46)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7c934a02c3dab46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7c934a02c3dab46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7c934a02c3dab46)]
    fn native_a7c934a02c3dab46(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7c934a02c3dab46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7c934a02c3dab46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A7C934A02C3DAB46, GROUP_NAME, "count_rust_v_d_a7c934a02c3dab46")]
    #[bench::empty(args = (0usize), setup = setup_rust_a7c934a02c3dab46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7c934a02c3dab46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7c934a02c3dab46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7c934a02c3dab46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7c934a02c3dab46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7c934a02c3dab46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7c934a02c3dab46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7c934a02c3dab46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7c934a02c3dab46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7c934a02c3dab46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7c934a02c3dab46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7c934a02c3dab46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7c934a02c3dab46)]
    fn rust_a7c934a02c3dab46(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7c934a02c3dab46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7c934a02c3dab46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7C934A02C3DAB46,
        GROUP_NAME,
        "count_rust_v_d_a7c934a02c3dab46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7c934a02c3dab46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7c934a02c3dab46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7c934a02c3dab46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7c934a02c3dab46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7c934a02c3dab46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7c934a02c3dab46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7c934a02c3dab46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7c934a02c3dab46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7c934a02c3dab46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7c934a02c3dab46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7c934a02c3dab46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7c934a02c3dab46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7c934a02c3dab46)]
    fn reference_a7c934a02c3dab46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7c934a02c3dab46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1287c7fb7d1980e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1287C7FB7D1980E7,
        GROUP_NAME,
        "count_pcre_0_2_idea_tp_1287c7fb7d1980e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1287c7fb7d1980e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1287c7fb7d1980e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1287c7fb7d1980e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1287c7fb7d1980e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1287c7fb7d1980e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1287c7fb7d1980e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1287c7fb7d1980e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1287c7fb7d1980e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_1287c7fb7d1980e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1287c7fb7d1980e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_1287c7fb7d1980e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1287c7fb7d1980e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1287c7fb7d1980e7)]
    fn native_1287c7fb7d1980e7(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1287c7fb7d1980e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1287c7fb7d1980e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1287C7FB7D1980E7,
        GROUP_NAME,
        "count_rust_0_2_idea_tp_1287c7fb7d1980e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1287c7fb7d1980e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1287c7fb7d1980e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1287c7fb7d1980e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1287c7fb7d1980e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1287c7fb7d1980e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1287c7fb7d1980e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1287c7fb7d1980e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1287c7fb7d1980e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1287c7fb7d1980e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1287c7fb7d1980e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1287c7fb7d1980e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1287c7fb7d1980e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1287c7fb7d1980e7)]
    fn rust_1287c7fb7d1980e7(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1287c7fb7d1980e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1287c7fb7d1980e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1287C7FB7D1980E7,
        GROUP_NAME,
        "count_rust_0_2_idea_tp_1287c7fb7d1980e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1287c7fb7d1980e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1287c7fb7d1980e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1287c7fb7d1980e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1287c7fb7d1980e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1287c7fb7d1980e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1287c7fb7d1980e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1287c7fb7d1980e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1287c7fb7d1980e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1287c7fb7d1980e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1287c7fb7d1980e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1287c7fb7d1980e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1287c7fb7d1980e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1287c7fb7d1980e7)]
    fn reference_1287c7fb7d1980e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1287c7fb7d1980e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef8eeeb1fd0b90ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF8EEEB1FD0B90AC,
        GROUP_NAME,
        "count_pcre_0_2_st_d_ef8eeeb1fd0b90ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef8eeeb1fd0b90ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef8eeeb1fd0b90ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef8eeeb1fd0b90ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef8eeeb1fd0b90ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef8eeeb1fd0b90ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef8eeeb1fd0b90ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef8eeeb1fd0b90ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef8eeeb1fd0b90ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef8eeeb1fd0b90ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef8eeeb1fd0b90ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef8eeeb1fd0b90ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef8eeeb1fd0b90ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef8eeeb1fd0b90ac)]
    fn native_ef8eeeb1fd0b90ac(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef8eeeb1fd0b90ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef8eeeb1fd0b90ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF8EEEB1FD0B90AC,
        GROUP_NAME,
        "count_rust_0_2_st_d_ef8eeeb1fd0b90ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef8eeeb1fd0b90ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef8eeeb1fd0b90ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef8eeeb1fd0b90ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef8eeeb1fd0b90ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef8eeeb1fd0b90ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef8eeeb1fd0b90ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef8eeeb1fd0b90ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef8eeeb1fd0b90ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef8eeeb1fd0b90ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef8eeeb1fd0b90ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef8eeeb1fd0b90ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef8eeeb1fd0b90ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef8eeeb1fd0b90ac)]
    fn rust_ef8eeeb1fd0b90ac(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef8eeeb1fd0b90ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef8eeeb1fd0b90ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF8EEEB1FD0B90AC,
        GROUP_NAME,
        "count_rust_0_2_st_d_ef8eeeb1fd0b90ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef8eeeb1fd0b90ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef8eeeb1fd0b90ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef8eeeb1fd0b90ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef8eeeb1fd0b90ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef8eeeb1fd0b90ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef8eeeb1fd0b90ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef8eeeb1fd0b90ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef8eeeb1fd0b90ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef8eeeb1fd0b90ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef8eeeb1fd0b90ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef8eeeb1fd0b90ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef8eeeb1fd0b90ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef8eeeb1fd0b90ac)]
    fn reference_ef8eeeb1fd0b90ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef8eeeb1fd0b90ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e3d3385563fd963(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E3D3385563FD963,
        GROUP_NAME,
        "count_pcre_0_2_h_d_2e3d3385563fd963"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e3d3385563fd963)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e3d3385563fd963)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e3d3385563fd963)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e3d3385563fd963)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e3d3385563fd963)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e3d3385563fd963)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e3d3385563fd963)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e3d3385563fd963)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e3d3385563fd963)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e3d3385563fd963)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e3d3385563fd963)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e3d3385563fd963)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e3d3385563fd963)]
    fn native_2e3d3385563fd963(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e3d3385563fd963"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e3d3385563fd963(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E3D3385563FD963,
        GROUP_NAME,
        "count_rust_0_2_h_d_2e3d3385563fd963"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e3d3385563fd963)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e3d3385563fd963)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e3d3385563fd963)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e3d3385563fd963)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e3d3385563fd963)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e3d3385563fd963)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e3d3385563fd963)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e3d3385563fd963)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e3d3385563fd963)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e3d3385563fd963)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e3d3385563fd963)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e3d3385563fd963)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e3d3385563fd963)]
    fn rust_2e3d3385563fd963(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e3d3385563fd963"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e3d3385563fd963(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E3D3385563FD963,
        GROUP_NAME,
        "count_rust_0_2_h_d_2e3d3385563fd963"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e3d3385563fd963)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e3d3385563fd963)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e3d3385563fd963)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e3d3385563fd963)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e3d3385563fd963)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e3d3385563fd963)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e3d3385563fd963)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e3d3385563fd963)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e3d3385563fd963)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e3d3385563fd963)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e3d3385563fd963)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e3d3385563fd963)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e3d3385563fd963)]
    fn reference_2e3d3385563fd963(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e3d3385563fd963"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3232f3bfbf1a55f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3232F3BFBF1A55F7,
        GROUP_NAME,
        "count_pcre_0_2_sony_ericsson_3232f3bfbf1a55f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3232f3bfbf1a55f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3232f3bfbf1a55f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3232f3bfbf1a55f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3232f3bfbf1a55f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3232f3bfbf1a55f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3232f3bfbf1a55f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3232f3bfbf1a55f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3232f3bfbf1a55f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_3232f3bfbf1a55f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3232f3bfbf1a55f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_3232f3bfbf1a55f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3232f3bfbf1a55f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3232f3bfbf1a55f7)]
    fn native_3232f3bfbf1a55f7(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3232f3bfbf1a55f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3232f3bfbf1a55f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3232F3BFBF1A55F7,
        GROUP_NAME,
        "count_rust_0_2_sony_ericsson_3232f3bfbf1a55f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3232f3bfbf1a55f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3232f3bfbf1a55f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3232f3bfbf1a55f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3232f3bfbf1a55f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3232f3bfbf1a55f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3232f3bfbf1a55f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3232f3bfbf1a55f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3232f3bfbf1a55f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3232f3bfbf1a55f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3232f3bfbf1a55f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3232f3bfbf1a55f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3232f3bfbf1a55f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3232f3bfbf1a55f7)]
    fn rust_3232f3bfbf1a55f7(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3232f3bfbf1a55f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3232f3bfbf1a55f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3232F3BFBF1A55F7,
        GROUP_NAME,
        "count_rust_0_2_sony_ericsson_3232f3bfbf1a55f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3232f3bfbf1a55f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3232f3bfbf1a55f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3232f3bfbf1a55f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3232f3bfbf1a55f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3232f3bfbf1a55f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3232f3bfbf1a55f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3232f3bfbf1a55f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3232f3bfbf1a55f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3232f3bfbf1a55f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3232f3bfbf1a55f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3232f3bfbf1a55f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3232f3bfbf1a55f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3232f3bfbf1a55f7)]
    fn reference_3232f3bfbf1a55f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3232f3bfbf1a55f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ffda760c2ae3b06c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFDA760C2AE3B06C,
        GROUP_NAME,
        "count_pcre_0_2_00_dz_ffda760c2ae3b06c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ffda760c2ae3b06c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffda760c2ae3b06c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffda760c2ae3b06c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffda760c2ae3b06c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffda760c2ae3b06c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffda760c2ae3b06c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffda760c2ae3b06c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffda760c2ae3b06c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffda760c2ae3b06c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffda760c2ae3b06c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffda760c2ae3b06c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffda760c2ae3b06c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffda760c2ae3b06c)]
    fn native_ffda760c2ae3b06c(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffda760c2ae3b06c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffda760c2ae3b06c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFDA760C2AE3B06C,
        GROUP_NAME,
        "count_rust_0_2_00_dz_ffda760c2ae3b06c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffda760c2ae3b06c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffda760c2ae3b06c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffda760c2ae3b06c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffda760c2ae3b06c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffda760c2ae3b06c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffda760c2ae3b06c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffda760c2ae3b06c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffda760c2ae3b06c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffda760c2ae3b06c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffda760c2ae3b06c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffda760c2ae3b06c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffda760c2ae3b06c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffda760c2ae3b06c)]
    fn rust_ffda760c2ae3b06c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffda760c2ae3b06c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffda760c2ae3b06c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFDA760C2AE3B06C,
        GROUP_NAME,
        "count_rust_0_2_00_dz_ffda760c2ae3b06c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffda760c2ae3b06c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffda760c2ae3b06c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffda760c2ae3b06c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffda760c2ae3b06c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffda760c2ae3b06c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffda760c2ae3b06c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffda760c2ae3b06c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffda760c2ae3b06c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffda760c2ae3b06c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffda760c2ae3b06c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffda760c2ae3b06c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffda760c2ae3b06c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffda760c2ae3b06c)]
    fn reference_ffda760c2ae3b06c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffda760c2ae3b06c"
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
                criterion::BenchmarkId::new(RUST_08A17C93E6B8DBE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08a17c93e6b8dbe6(regime);
                    bencher.iter(|| rust_08a17c93e6b8dbe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08A17C93E6B8DBE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08a17c93e6b8dbe6(regime);
                    bencher.iter(|| reference_08a17c93e6b8dbe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1453087DCE83FE46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1453087dce83fe46(regime);
                    bencher.iter(|| rust_1453087dce83fe46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1453087DCE83FE46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1453087dce83fe46(regime);
                    bencher.iter(|| reference_1453087dce83fe46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BF0D63EEA32097C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bf0d63eea32097c(regime);
                    bencher.iter(|| rust_1bf0d63eea32097c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BF0D63EEA32097C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bf0d63eea32097c(regime);
                    bencher.iter(|| reference_1bf0d63eea32097c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5402BDC1BF27FF5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5402bdc1bf27ff5e(regime);
                    bencher.iter(|| rust_5402bdc1bf27ff5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5402BDC1BF27FF5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5402bdc1bf27ff5e(regime);
                    bencher.iter(|| reference_5402bdc1bf27ff5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FCFB40C042C8EE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fcfb40c042c8ee4(regime);
                    bencher.iter(|| rust_6fcfb40c042c8ee4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FCFB40C042C8EE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fcfb40c042c8ee4(regime);
                    bencher.iter(|| reference_6fcfb40c042c8ee4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9C68648FD7CB6C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9c68648fd7cb6c6(regime);
                    bencher.iter(|| rust_b9c68648fd7cb6c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9C68648FD7CB6C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9c68648fd7cb6c6(regime);
                    bencher.iter(|| reference_b9c68648fd7cb6c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBA6051B60DD6A68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dba6051b60dd6a68(regime);
                    bencher.iter(|| rust_dba6051b60dd6a68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBA6051B60DD6A68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dba6051b60dd6a68(regime);
                    bencher.iter(|| reference_dba6051b60dd6a68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5869CF3E4E594D7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5869cf3e4e594d7e(regime);
                    bencher.iter(|| native_5869cf3e4e594d7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5869CF3E4E594D7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5869cf3e4e594d7e(regime);
                    bencher.iter(|| rust_5869cf3e4e594d7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5869CF3E4E594D7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5869cf3e4e594d7e(regime);
                    bencher.iter(|| reference_5869cf3e4e594d7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB77F2B72215349D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db77f2b72215349d(regime);
                    bencher.iter(|| native_db77f2b72215349d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB77F2B72215349D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db77f2b72215349d(regime);
                    bencher.iter(|| rust_db77f2b72215349d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB77F2B72215349D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db77f2b72215349d(regime);
                    bencher.iter(|| reference_db77f2b72215349d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E6FFA73BC1A89EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e6ffa73bc1a89ee(regime);
                    bencher.iter(|| rust_7e6ffa73bc1a89ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E6FFA73BC1A89EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e6ffa73bc1a89ee(regime);
                    bencher.iter(|| reference_7e6ffa73bc1a89ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFBC87A1695B3D9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffbc87a1695b3d9a(regime);
                    bencher.iter(|| native_ffbc87a1695b3d9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFBC87A1695B3D9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffbc87a1695b3d9a(regime);
                    bencher.iter(|| rust_ffbc87a1695b3d9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFBC87A1695B3D9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffbc87a1695b3d9a(regime);
                    bencher.iter(|| reference_ffbc87a1695b3d9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25A33EA0CCC1B712.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25a33ea0ccc1b712(regime);
                    bencher.iter(|| rust_25a33ea0ccc1b712(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25A33EA0CCC1B712.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25a33ea0ccc1b712(regime);
                    bencher.iter(|| reference_25a33ea0ccc1b712(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57FEC4D2C0C1710F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57fec4d2c0c1710f(regime);
                    bencher.iter(|| rust_57fec4d2c0c1710f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57FEC4D2C0C1710F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57fec4d2c0c1710f(regime);
                    bencher.iter(|| reference_57fec4d2c0c1710f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B2B2AAEE66A692C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b2b2aaee66a692c(regime);
                    bencher.iter(|| rust_6b2b2aaee66a692c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B2B2AAEE66A692C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b2b2aaee66a692c(regime);
                    bencher.iter(|| reference_6b2b2aaee66a692c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8316F40A4663484F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8316f40a4663484f(regime);
                    bencher.iter(|| rust_8316f40a4663484f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8316F40A4663484F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8316f40a4663484f(regime);
                    bencher.iter(|| reference_8316f40a4663484f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96EDD9E3D7F9D5C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96edd9e3d7f9d5c7(regime);
                    bencher.iter(|| rust_96edd9e3d7f9d5c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96EDD9E3D7F9D5C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96edd9e3d7f9d5c7(regime);
                    bencher.iter(|| reference_96edd9e3d7f9d5c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9970C1E3AEF5D7FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9970c1e3aef5d7fb(regime);
                    bencher.iter(|| rust_9970c1e3aef5d7fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9970C1E3AEF5D7FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9970c1e3aef5d7fb(regime);
                    bencher.iter(|| reference_9970c1e3aef5d7fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA904567806701C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da904567806701c1(regime);
                    bencher.iter(|| rust_da904567806701c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA904567806701C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da904567806701c1(regime);
                    bencher.iter(|| reference_da904567806701c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BF5DDEAA8533D94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bf5ddeaa8533d94(regime);
                    bencher.iter(|| rust_2bf5ddeaa8533d94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BF5DDEAA8533D94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bf5ddeaa8533d94(regime);
                    bencher.iter(|| reference_2bf5ddeaa8533d94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABE039734CB3F453.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abe039734cb3f453(regime);
                    bencher.iter(|| rust_abe039734cb3f453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABE039734CB3F453.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abe039734cb3f453(regime);
                    bencher.iter(|| reference_abe039734cb3f453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D980B43E6A6474C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d980b43e6a6474c5(regime);
                    bencher.iter(|| rust_d980b43e6a6474c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D980B43E6A6474C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d980b43e6a6474c5(regime);
                    bencher.iter(|| reference_d980b43e6a6474c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56167C5C161CCC36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56167c5c161ccc36(regime);
                    bencher.iter(|| rust_56167c5c161ccc36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56167C5C161CCC36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56167c5c161ccc36(regime);
                    bencher.iter(|| reference_56167c5c161ccc36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04DE7532BD0792CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04de7532bd0792ca(regime);
                    bencher.iter(|| rust_04de7532bd0792ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04DE7532BD0792CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04de7532bd0792ca(regime);
                    bencher.iter(|| reference_04de7532bd0792ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D3082F4E26B26B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d3082f4e26b26b8(regime);
                    bencher.iter(|| rust_7d3082f4e26b26b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D3082F4E26B26B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d3082f4e26b26b8(regime);
                    bencher.iter(|| reference_7d3082f4e26b26b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D97E936869FA274A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d97e936869fa274a(regime);
                    bencher.iter(|| rust_d97e936869fa274a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D97E936869FA274A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d97e936869fa274a(regime);
                    bencher.iter(|| reference_d97e936869fa274a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69A81C018A61DA76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69a81c018a61da76(regime);
                    bencher.iter(|| native_69a81c018a61da76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69A81C018A61DA76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69a81c018a61da76(regime);
                    bencher.iter(|| rust_69a81c018a61da76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69A81C018A61DA76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69a81c018a61da76(regime);
                    bencher.iter(|| reference_69a81c018a61da76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7C934A02C3DAB46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7c934a02c3dab46(regime);
                    bencher.iter(|| native_a7c934a02c3dab46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7C934A02C3DAB46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7c934a02c3dab46(regime);
                    bencher.iter(|| rust_a7c934a02c3dab46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7C934A02C3DAB46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7c934a02c3dab46(regime);
                    bencher.iter(|| reference_a7c934a02c3dab46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1287C7FB7D1980E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1287c7fb7d1980e7(regime);
                    bencher.iter(|| native_1287c7fb7d1980e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1287C7FB7D1980E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1287c7fb7d1980e7(regime);
                    bencher.iter(|| rust_1287c7fb7d1980e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1287C7FB7D1980E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1287c7fb7d1980e7(regime);
                    bencher.iter(|| reference_1287c7fb7d1980e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF8EEEB1FD0B90AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef8eeeb1fd0b90ac(regime);
                    bencher.iter(|| native_ef8eeeb1fd0b90ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF8EEEB1FD0B90AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef8eeeb1fd0b90ac(regime);
                    bencher.iter(|| rust_ef8eeeb1fd0b90ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF8EEEB1FD0B90AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef8eeeb1fd0b90ac(regime);
                    bencher.iter(|| reference_ef8eeeb1fd0b90ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E3D3385563FD963.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e3d3385563fd963(regime);
                    bencher.iter(|| native_2e3d3385563fd963(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E3D3385563FD963.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e3d3385563fd963(regime);
                    bencher.iter(|| rust_2e3d3385563fd963(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E3D3385563FD963.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e3d3385563fd963(regime);
                    bencher.iter(|| reference_2e3d3385563fd963(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3232F3BFBF1A55F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3232f3bfbf1a55f7(regime);
                    bencher.iter(|| native_3232f3bfbf1a55f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3232F3BFBF1A55F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3232f3bfbf1a55f7(regime);
                    bencher.iter(|| rust_3232f3bfbf1a55f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3232F3BFBF1A55F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3232f3bfbf1a55f7(regime);
                    bencher.iter(|| reference_3232f3bfbf1a55f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFDA760C2AE3B06C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffda760c2ae3b06c(regime);
                    bencher.iter(|| native_ffda760c2ae3b06c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFDA760C2AE3B06C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffda760c2ae3b06c(regime);
                    bencher.iter(|| rust_ffda760c2ae3b06c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFDA760C2AE3B06C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffda760c2ae3b06c(regime);
                    bencher.iter(|| reference_ffda760c2ae3b06c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_08A17C93E6B8DBE6 , REFERENCE_08A17C93E6B8DBE6 , RUST_1453087DCE83FE46 , REFERENCE_1453087DCE83FE46 , RUST_1BF0D63EEA32097C , REFERENCE_1BF0D63EEA32097C , RUST_5402BDC1BF27FF5E , REFERENCE_5402BDC1BF27FF5E , RUST_6FCFB40C042C8EE4 , REFERENCE_6FCFB40C042C8EE4 , RUST_B9C68648FD7CB6C6 , REFERENCE_B9C68648FD7CB6C6 , RUST_DBA6051B60DD6A68 , REFERENCE_DBA6051B60DD6A68 , NATIVE_5869CF3E4E594D7E , RUST_5869CF3E4E594D7E , REFERENCE_5869CF3E4E594D7E , NATIVE_DB77F2B72215349D , RUST_DB77F2B72215349D , REFERENCE_DB77F2B72215349D , RUST_7E6FFA73BC1A89EE , REFERENCE_7E6FFA73BC1A89EE , NATIVE_FFBC87A1695B3D9A , RUST_FFBC87A1695B3D9A , REFERENCE_FFBC87A1695B3D9A , RUST_25A33EA0CCC1B712 , REFERENCE_25A33EA0CCC1B712 , RUST_57FEC4D2C0C1710F , REFERENCE_57FEC4D2C0C1710F , RUST_6B2B2AAEE66A692C , REFERENCE_6B2B2AAEE66A692C , RUST_8316F40A4663484F , REFERENCE_8316F40A4663484F , RUST_96EDD9E3D7F9D5C7 , REFERENCE_96EDD9E3D7F9D5C7 , RUST_9970C1E3AEF5D7FB , REFERENCE_9970C1E3AEF5D7FB , RUST_DA904567806701C1 , REFERENCE_DA904567806701C1 , RUST_2BF5DDEAA8533D94 , REFERENCE_2BF5DDEAA8533D94 , RUST_ABE039734CB3F453 , REFERENCE_ABE039734CB3F453 , RUST_D980B43E6A6474C5 , REFERENCE_D980B43E6A6474C5 , RUST_56167C5C161CCC36 , REFERENCE_56167C5C161CCC36 , RUST_04DE7532BD0792CA , REFERENCE_04DE7532BD0792CA , RUST_7D3082F4E26B26B8 , REFERENCE_7D3082F4E26B26B8 , RUST_D97E936869FA274A , REFERENCE_D97E936869FA274A , NATIVE_69A81C018A61DA76 , RUST_69A81C018A61DA76 , REFERENCE_69A81C018A61DA76 , NATIVE_A7C934A02C3DAB46 , RUST_A7C934A02C3DAB46 , REFERENCE_A7C934A02C3DAB46 , NATIVE_1287C7FB7D1980E7 , RUST_1287C7FB7D1980E7 , REFERENCE_1287C7FB7D1980E7 , NATIVE_EF8EEEB1FD0B90AC , RUST_EF8EEEB1FD0B90AC , REFERENCE_EF8EEEB1FD0B90AC , NATIVE_2E3D3385563FD963 , RUST_2E3D3385563FD963 , REFERENCE_2E3D3385563FD963 , NATIVE_3232F3BFBF1A55F7 , RUST_3232F3BFBF1A55F7 , REFERENCE_3232F3BFBF1A55F7 , NATIVE_FFDA760C2AE3B06C , RUST_FFDA760C2AE3B06C , REFERENCE_FFDA760C2AE3B06C] , } , } ,);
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
