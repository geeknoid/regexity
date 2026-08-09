//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_033";
regexity::regex!(
    Native0,
    "CFNetwork/9.{0,100} Darwin/17\\.6\\.\\d+",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "CFNetwork/9.{0,100} Darwin/17\\.6\\.\\d+",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "CFNetwork/12.{0,100} Darwin/20\\.1\\.\\d+",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "CFNetwork/12.{0,100} Darwin/20\\.1\\.\\d+",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "CFNetwork/7.{0,100} Darwin/15\\.4\\.\\d+",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "CFNetwork/7.{0,100} Darwin/15\\.4\\.\\d+",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "CFNetwork/9.{0,100} Darwin/18\\.5\\.\\d+",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "CFNetwork/9.{0,100} Darwin/18\\.5\\.\\d+",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "CFNetwork/9.{0,100} Darwin/18\\.0\\.\\d+",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "CFNetwork/9.{0,100} Darwin/18\\.0\\.\\d+",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "CFNetwork/11.{0,100} Darwin/19\\.3\\.\\d+",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "CFNetwork/11.{0,100} Darwin/19\\.3\\.\\d+",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "CFNetwork/7.{0,100} Darwin/15\\.5\\.\\d+",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "CFNetwork/7.{0,100} Darwin/15\\.5\\.\\d+",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "CFNetwork/8.{0,100} Darwin/17\\.3\\.\\d+",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "CFNetwork/8.{0,100} Darwin/17\\.3\\.\\d+",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "CFNetwork/13.{0,100} Darwin/21\\.0\\.\\d+",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "CFNetwork/13.{0,100} Darwin/21\\.0\\.\\d+",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "CFNetwork/9.{0,100} Darwin/18\\.7\\.\\d+",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "CFNetwork/9.{0,100} Darwin/18\\.7\\.\\d+",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "CFNetwork/11.{0,100} Darwin/19\\.2\\.\\d+",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "CFNetwork/11.{0,100} Darwin/19\\.2\\.\\d+",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "CFNetwork/11.{0,100} Darwin/19\\.5\\.\\d+",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "CFNetwork/11.{0,100} Darwin/19\\.5\\.\\d+",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "CFNetwork/13.{0,100} Darwin/21\\.3\\.\\d+",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "CFNetwork/13.{0,100} Darwin/21\\.3\\.\\d+",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "CFNetwork/13.{0,100} Darwin/21\\.2\\.\\d+",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "CFNetwork/13.{0,100} Darwin/21\\.2\\.\\d+",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "CFNetwork/11.{0,100} Darwin/19\\.4\\.\\d+",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "CFNetwork/11.{0,100} Darwin/19\\.4\\.\\d+",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "CFNetwork/8.{0,100} Darwin/16\\.5\\.\\d+",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "CFNetwork/8.{0,100} Darwin/16\\.5\\.\\d+",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "CFNetwork/9.{0,100} Darwin/18\\.2\\.\\d+",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "CFNetwork/9.{0,100} Darwin/18\\.2\\.\\d+",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "CFNetwork/13.{0,100} Darwin/21\\.5\\.\\d+",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "CFNetwork/13.{0,100} Darwin/21\\.5\\.\\d+",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "CFNetwork/8.{0,100} Darwin/17\\.0\\.\\d+",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "CFNetwork/8.{0,100} Darwin/17\\.0\\.\\d+",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "CFNetwork/12.{0,100} Darwin/20\\.5\\.\\d+",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "CFNetwork/12.{0,100} Darwin/20\\.5\\.\\d+",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "CFNetwork/8.{0,100} Darwin/17\\.4\\.\\d+",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "CFNetwork/8.{0,100} Darwin/17\\.4\\.\\d+",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "CFNetwork/9.{0,100} Darwin/18\\.6\\.\\d+",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "CFNetwork/9.{0,100} Darwin/18\\.6\\.\\d+",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "CFNetwork/12.{0,100} Darwin/20\\.4\\.\\d+",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "CFNetwork/12.{0,100} Darwin/20\\.4\\.\\d+",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "CFNetwork/12.{0,100} Darwin/20\\.2\\.\\d+",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "CFNetwork/12.{0,100} Darwin/20\\.2\\.\\d+",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "CFNetwork/12.{0,100} Darwin/20\\.6\\.\\d+",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "CFNetwork/12.{0,100} Darwin/20\\.6\\.\\d+",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "CFNetwork/9.{0,100} Darwin/17\\.7\\.\\d+",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "CFNetwork/9.{0,100} Darwin/17\\.7\\.\\d+",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "CFNetwork/.{0,100} Darwin/17\\.\\d+.{0,100}\\(x86_64\\)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "CFNetwork/.{0,100} Darwin/17\\.\\d+.{0,100}\\(x86_64\\)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "CFNetwork/8.{0,100} Darwin/15\\.\\d+.{0,100}\\(x86_64\\)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "CFNetwork/8.{0,100} Darwin/15\\.\\d+.{0,100}\\(x86_64\\)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "CFNetwork/.{0,100} Darwin/16\\.\\d+.{0,100}\\(x86_64\\)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "CFNetwork/.{0,100} Darwin/16\\.\\d+.{0,100}\\(x86_64\\)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "CFNetwork/.{0,100} Darwin/\\d+\\.\\d+\\.\\d+ \\(x86_64\\)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "CFNetwork/.{0,100} Darwin/\\d+\\.\\d+\\.\\d+ \\(x86_64\\)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "declare\\S?\\([^)]+\\)\\S?;", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "declare\\S?\\([^)]+\\)\\S?;", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\(metadata[\\s]{0,3}\\([A-Za-z]{1,20} \"\\\\",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\(metadata[\\s]{0,3}\\([A-Za-z]{1,20} \"\\\\",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4730usize,
        id: "498195d070bad4c8",
        pattern: "CFNetwork/9.{0,100} Darwin/17\\.6\\.\\d+",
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
        index: 4697usize,
        id: "49e50ba2c31537b3",
        pattern: "CFNetwork/12.{0,100} Darwin/20\\.1\\.\\d+",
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
        index: 4714usize,
        id: "4b66142fdabe427a",
        pattern: "CFNetwork/7.{0,100} Darwin/15\\.4\\.\\d+",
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
        index: 4734usize,
        id: "4b90d48bf1b7dea2",
        pattern: "CFNetwork/9.{0,100} Darwin/18\\.5\\.\\d+",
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
        index: 4732usize,
        id: "503cbd062977efe7",
        pattern: "CFNetwork/9.{0,100} Darwin/18\\.0\\.\\d+",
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
        index: 4693usize,
        id: "567eab594a4c97a0",
        pattern: "CFNetwork/11.{0,100} Darwin/19\\.3\\.\\d+",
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
        index: 4715usize,
        id: "63084cffd5d291a3",
        pattern: "CFNetwork/7.{0,100} Darwin/15\\.5\\.\\d+",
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
        index: 4725usize,
        id: "68a39155e0484b92",
        pattern: "CFNetwork/8.{0,100} Darwin/17\\.3\\.\\d+",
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
        index: 4703usize,
        id: "6df0b4585d2455d6",
        pattern: "CFNetwork/13.{0,100} Darwin/21\\.0\\.\\d+",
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
        index: 4736usize,
        id: "718a7eb2b4b9b2f4",
        pattern: "CFNetwork/9.{0,100} Darwin/18\\.7\\.\\d+",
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
        index: 4692usize,
        id: "776a59b4640d3c41",
        pattern: "CFNetwork/11.{0,100} Darwin/19\\.2\\.\\d+",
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
        index: 4695usize,
        id: "7c89a6cc0f82cf62",
        pattern: "CFNetwork/11.{0,100} Darwin/19\\.5\\.\\d+",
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
        index: 4706usize,
        id: "83661bc7e59dc5a9",
        pattern: "CFNetwork/13.{0,100} Darwin/21\\.3\\.\\d+",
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
        index: 4705usize,
        id: "9544691d3a011828",
        pattern: "CFNetwork/13.{0,100} Darwin/21\\.2\\.\\d+",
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
        index: 4694usize,
        id: "9aaab3af21dd338b",
        pattern: "CFNetwork/11.{0,100} Darwin/19\\.4\\.\\d+",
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
        index: 4720usize,
        id: "9b65fc3f58a0767b",
        pattern: "CFNetwork/8.{0,100} Darwin/16\\.5\\.\\d+",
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
        index: 4733usize,
        id: "a05c876f6126c981",
        pattern: "CFNetwork/9.{0,100} Darwin/18\\.2\\.\\d+",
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
        index: 4708usize,
        id: "a97aa5eea8b62b53",
        pattern: "CFNetwork/13.{0,100} Darwin/21\\.5\\.\\d+",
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
        index: 4723usize,
        id: "adbcdab67fead9a5",
        pattern: "CFNetwork/8.{0,100} Darwin/17\\.0\\.\\d+",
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
        index: 4701usize,
        id: "af3331dbaee33e8f",
        pattern: "CFNetwork/12.{0,100} Darwin/20\\.5\\.\\d+",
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
        index: 4726usize,
        id: "b8333bb0c1203471",
        pattern: "CFNetwork/8.{0,100} Darwin/17\\.4\\.\\d+",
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
        index: 4735usize,
        id: "b99731587b3ade75",
        pattern: "CFNetwork/9.{0,100} Darwin/18\\.6\\.\\d+",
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
        index: 4700usize,
        id: "bd34ab22785a7a36",
        pattern: "CFNetwork/12.{0,100} Darwin/20\\.4\\.\\d+",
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
        index: 4698usize,
        id: "cefcb49300235cbc",
        pattern: "CFNetwork/12.{0,100} Darwin/20\\.2\\.\\d+",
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
        index: 4702usize,
        id: "df29ced63c5ecf88",
        pattern: "CFNetwork/12.{0,100} Darwin/20\\.6\\.\\d+",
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
        index: 4731usize,
        id: "ec966ecd53c6c5c9",
        pattern: "CFNetwork/9.{0,100} Darwin/17\\.7\\.\\d+",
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
        index: 4685usize,
        id: "51e25a421afb4d82",
        pattern: "CFNetwork/.{0,100} Darwin/17\\.\\d+.{0,100}\\(x86_64\\)",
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
        index: 4719usize,
        id: "655f322cede51cf2",
        pattern: "CFNetwork/8.{0,100} Darwin/15\\.\\d+.{0,100}\\(x86_64\\)",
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
        index: 4684usize,
        id: "bcceb55e02d337bb",
        pattern: "CFNetwork/.{0,100} Darwin/16\\.\\d+.{0,100}\\(x86_64\\)",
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
        index: 4690usize,
        id: "ad4520041abdb6e9",
        pattern: "CFNetwork/.{0,100} Darwin/\\d+\\.\\d+\\.\\d+ \\(x86_64\\)",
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
        index: 13196usize,
        id: "a27ed7f8ebe995eb",
        pattern: "declare\\S?\\([^)]+\\)\\S?;",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Runner/Phpt/TestCase.php",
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
        index: 6545usize,
        id: "1abb7034d892973b",
        pattern: "\\(metadata[\\s]{0,3}\\([A-Za-z]{1,20} \"\\\\",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/exploit_gitlab_cve_2021_22205.yar",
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
    fn setup_rust_498195d070bad4c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_498195D070BAD4C8,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_498195d070bad4c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_498195d070bad4c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_498195d070bad4c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_498195d070bad4c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_498195d070bad4c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_498195d070bad4c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_498195d070bad4c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_498195d070bad4c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_498195d070bad4c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_498195d070bad4c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_498195d070bad4c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_498195d070bad4c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_498195d070bad4c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_498195d070bad4c8)]
    fn rust_498195d070bad4c8(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_498195d070bad4c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_498195d070bad4c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_498195D070BAD4C8,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_498195d070bad4c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_498195d070bad4c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_498195d070bad4c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_498195d070bad4c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_498195d070bad4c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_498195d070bad4c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_498195d070bad4c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_498195d070bad4c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_498195d070bad4c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_498195d070bad4c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_498195d070bad4c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_498195d070bad4c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_498195d070bad4c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_498195d070bad4c8)]
    fn reference_498195d070bad4c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_498195d070bad4c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49e50ba2c31537b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49E50BA2C31537B3,
        GROUP_NAME,
        "count_rust_cfnetwork_12_0_100_49e50ba2c31537b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49e50ba2c31537b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49e50ba2c31537b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49e50ba2c31537b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49e50ba2c31537b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49e50ba2c31537b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49e50ba2c31537b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49e50ba2c31537b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49e50ba2c31537b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49e50ba2c31537b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49e50ba2c31537b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49e50ba2c31537b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49e50ba2c31537b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49e50ba2c31537b3)]
    fn rust_49e50ba2c31537b3(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49e50ba2c31537b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49e50ba2c31537b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49E50BA2C31537B3,
        GROUP_NAME,
        "count_rust_cfnetwork_12_0_100_49e50ba2c31537b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49e50ba2c31537b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49e50ba2c31537b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49e50ba2c31537b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49e50ba2c31537b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49e50ba2c31537b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49e50ba2c31537b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49e50ba2c31537b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49e50ba2c31537b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49e50ba2c31537b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49e50ba2c31537b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49e50ba2c31537b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49e50ba2c31537b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49e50ba2c31537b3)]
    fn reference_49e50ba2c31537b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49e50ba2c31537b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b66142fdabe427a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B66142FDABE427A,
        GROUP_NAME,
        "count_rust_cfnetwork_7_0_100_4b66142fdabe427a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b66142fdabe427a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b66142fdabe427a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b66142fdabe427a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b66142fdabe427a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b66142fdabe427a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b66142fdabe427a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b66142fdabe427a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b66142fdabe427a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b66142fdabe427a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b66142fdabe427a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b66142fdabe427a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b66142fdabe427a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b66142fdabe427a)]
    fn rust_4b66142fdabe427a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b66142fdabe427a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b66142fdabe427a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B66142FDABE427A,
        GROUP_NAME,
        "count_rust_cfnetwork_7_0_100_4b66142fdabe427a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b66142fdabe427a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b66142fdabe427a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b66142fdabe427a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b66142fdabe427a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b66142fdabe427a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b66142fdabe427a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b66142fdabe427a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b66142fdabe427a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b66142fdabe427a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b66142fdabe427a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b66142fdabe427a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b66142fdabe427a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b66142fdabe427a)]
    fn reference_4b66142fdabe427a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b66142fdabe427a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b90d48bf1b7dea2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B90D48BF1B7DEA2,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_4b90d48bf1b7dea2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b90d48bf1b7dea2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b90d48bf1b7dea2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b90d48bf1b7dea2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b90d48bf1b7dea2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b90d48bf1b7dea2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b90d48bf1b7dea2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b90d48bf1b7dea2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b90d48bf1b7dea2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b90d48bf1b7dea2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b90d48bf1b7dea2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b90d48bf1b7dea2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b90d48bf1b7dea2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b90d48bf1b7dea2)]
    fn rust_4b90d48bf1b7dea2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b90d48bf1b7dea2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b90d48bf1b7dea2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B90D48BF1B7DEA2,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_4b90d48bf1b7dea2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b90d48bf1b7dea2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b90d48bf1b7dea2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b90d48bf1b7dea2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b90d48bf1b7dea2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b90d48bf1b7dea2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b90d48bf1b7dea2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b90d48bf1b7dea2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b90d48bf1b7dea2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b90d48bf1b7dea2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b90d48bf1b7dea2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b90d48bf1b7dea2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b90d48bf1b7dea2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b90d48bf1b7dea2)]
    fn reference_4b90d48bf1b7dea2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b90d48bf1b7dea2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_503cbd062977efe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_503CBD062977EFE7,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_503cbd062977efe7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_503cbd062977efe7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_503cbd062977efe7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_503cbd062977efe7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_503cbd062977efe7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_503cbd062977efe7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_503cbd062977efe7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_503cbd062977efe7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_503cbd062977efe7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_503cbd062977efe7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_503cbd062977efe7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_503cbd062977efe7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_503cbd062977efe7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_503cbd062977efe7)]
    fn rust_503cbd062977efe7(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_503cbd062977efe7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_503cbd062977efe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_503CBD062977EFE7,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_503cbd062977efe7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_503cbd062977efe7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_503cbd062977efe7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_503cbd062977efe7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_503cbd062977efe7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_503cbd062977efe7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_503cbd062977efe7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_503cbd062977efe7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_503cbd062977efe7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_503cbd062977efe7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_503cbd062977efe7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_503cbd062977efe7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_503cbd062977efe7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_503cbd062977efe7)]
    fn reference_503cbd062977efe7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_503cbd062977efe7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_567eab594a4c97a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_567EAB594A4C97A0,
        GROUP_NAME,
        "count_rust_cfnetwork_11_0_100_567eab594a4c97a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_567eab594a4c97a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_567eab594a4c97a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_567eab594a4c97a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_567eab594a4c97a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_567eab594a4c97a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_567eab594a4c97a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_567eab594a4c97a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_567eab594a4c97a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_567eab594a4c97a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_567eab594a4c97a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_567eab594a4c97a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_567eab594a4c97a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_567eab594a4c97a0)]
    fn rust_567eab594a4c97a0(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_567eab594a4c97a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_567eab594a4c97a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_567EAB594A4C97A0,
        GROUP_NAME,
        "count_rust_cfnetwork_11_0_100_567eab594a4c97a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_567eab594a4c97a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_567eab594a4c97a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_567eab594a4c97a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_567eab594a4c97a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_567eab594a4c97a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_567eab594a4c97a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_567eab594a4c97a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_567eab594a4c97a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_567eab594a4c97a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_567eab594a4c97a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_567eab594a4c97a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_567eab594a4c97a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_567eab594a4c97a0)]
    fn reference_567eab594a4c97a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_567eab594a4c97a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63084cffd5d291a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63084CFFD5D291A3,
        GROUP_NAME,
        "count_rust_cfnetwork_7_0_100_63084cffd5d291a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63084cffd5d291a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63084cffd5d291a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63084cffd5d291a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63084cffd5d291a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63084cffd5d291a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63084cffd5d291a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63084cffd5d291a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63084cffd5d291a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63084cffd5d291a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63084cffd5d291a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63084cffd5d291a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63084cffd5d291a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63084cffd5d291a3)]
    fn rust_63084cffd5d291a3(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63084cffd5d291a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63084cffd5d291a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63084CFFD5D291A3,
        GROUP_NAME,
        "count_rust_cfnetwork_7_0_100_63084cffd5d291a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63084cffd5d291a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63084cffd5d291a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63084cffd5d291a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63084cffd5d291a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63084cffd5d291a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63084cffd5d291a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63084cffd5d291a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63084cffd5d291a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63084cffd5d291a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63084cffd5d291a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63084cffd5d291a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63084cffd5d291a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63084cffd5d291a3)]
    fn reference_63084cffd5d291a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63084cffd5d291a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68a39155e0484b92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68A39155E0484B92,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_68a39155e0484b92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68a39155e0484b92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68a39155e0484b92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68a39155e0484b92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68a39155e0484b92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68a39155e0484b92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68a39155e0484b92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68a39155e0484b92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68a39155e0484b92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68a39155e0484b92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68a39155e0484b92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68a39155e0484b92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68a39155e0484b92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68a39155e0484b92)]
    fn rust_68a39155e0484b92(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68a39155e0484b92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68a39155e0484b92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68A39155E0484B92,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_68a39155e0484b92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68a39155e0484b92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68a39155e0484b92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68a39155e0484b92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68a39155e0484b92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68a39155e0484b92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68a39155e0484b92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68a39155e0484b92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68a39155e0484b92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68a39155e0484b92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68a39155e0484b92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68a39155e0484b92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68a39155e0484b92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68a39155e0484b92)]
    fn reference_68a39155e0484b92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68a39155e0484b92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6df0b4585d2455d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DF0B4585D2455D6,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_6df0b4585d2455d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6df0b4585d2455d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6df0b4585d2455d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6df0b4585d2455d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6df0b4585d2455d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6df0b4585d2455d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6df0b4585d2455d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6df0b4585d2455d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6df0b4585d2455d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6df0b4585d2455d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6df0b4585d2455d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6df0b4585d2455d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6df0b4585d2455d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6df0b4585d2455d6)]
    fn rust_6df0b4585d2455d6(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6df0b4585d2455d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6df0b4585d2455d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DF0B4585D2455D6,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_6df0b4585d2455d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6df0b4585d2455d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6df0b4585d2455d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6df0b4585d2455d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6df0b4585d2455d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6df0b4585d2455d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6df0b4585d2455d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6df0b4585d2455d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6df0b4585d2455d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6df0b4585d2455d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6df0b4585d2455d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6df0b4585d2455d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6df0b4585d2455d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6df0b4585d2455d6)]
    fn reference_6df0b4585d2455d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6df0b4585d2455d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_718a7eb2b4b9b2f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_718A7EB2B4B9B2F4,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_718a7eb2b4b9b2f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_718a7eb2b4b9b2f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_718a7eb2b4b9b2f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_718a7eb2b4b9b2f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_718a7eb2b4b9b2f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_718a7eb2b4b9b2f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_718a7eb2b4b9b2f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_718a7eb2b4b9b2f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_718a7eb2b4b9b2f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_718a7eb2b4b9b2f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_718a7eb2b4b9b2f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_718a7eb2b4b9b2f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_718a7eb2b4b9b2f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_718a7eb2b4b9b2f4)]
    fn rust_718a7eb2b4b9b2f4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_718a7eb2b4b9b2f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_718a7eb2b4b9b2f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_718A7EB2B4B9B2F4,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_718a7eb2b4b9b2f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_718a7eb2b4b9b2f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_718a7eb2b4b9b2f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_718a7eb2b4b9b2f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_718a7eb2b4b9b2f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_718a7eb2b4b9b2f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_718a7eb2b4b9b2f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_718a7eb2b4b9b2f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_718a7eb2b4b9b2f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_718a7eb2b4b9b2f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_718a7eb2b4b9b2f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_718a7eb2b4b9b2f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_718a7eb2b4b9b2f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_718a7eb2b4b9b2f4)]
    fn reference_718a7eb2b4b9b2f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_718a7eb2b4b9b2f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_776a59b4640d3c41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_776A59B4640D3C41,
        GROUP_NAME,
        "count_rust_cfnetwork_11_0_100_776a59b4640d3c41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_776a59b4640d3c41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_776a59b4640d3c41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_776a59b4640d3c41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_776a59b4640d3c41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_776a59b4640d3c41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_776a59b4640d3c41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_776a59b4640d3c41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_776a59b4640d3c41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_776a59b4640d3c41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_776a59b4640d3c41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_776a59b4640d3c41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_776a59b4640d3c41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_776a59b4640d3c41)]
    fn rust_776a59b4640d3c41(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_776a59b4640d3c41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_776a59b4640d3c41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_776A59B4640D3C41,
        GROUP_NAME,
        "count_rust_cfnetwork_11_0_100_776a59b4640d3c41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_776a59b4640d3c41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_776a59b4640d3c41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_776a59b4640d3c41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_776a59b4640d3c41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_776a59b4640d3c41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_776a59b4640d3c41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_776a59b4640d3c41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_776a59b4640d3c41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_776a59b4640d3c41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_776a59b4640d3c41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_776a59b4640d3c41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_776a59b4640d3c41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_776a59b4640d3c41)]
    fn reference_776a59b4640d3c41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_776a59b4640d3c41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c89a6cc0f82cf62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C89A6CC0F82CF62,
        GROUP_NAME,
        "count_rust_cfnetwork_11_0_100_7c89a6cc0f82cf62"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c89a6cc0f82cf62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c89a6cc0f82cf62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c89a6cc0f82cf62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c89a6cc0f82cf62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c89a6cc0f82cf62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c89a6cc0f82cf62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c89a6cc0f82cf62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c89a6cc0f82cf62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c89a6cc0f82cf62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c89a6cc0f82cf62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c89a6cc0f82cf62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c89a6cc0f82cf62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c89a6cc0f82cf62)]
    fn rust_7c89a6cc0f82cf62(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c89a6cc0f82cf62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c89a6cc0f82cf62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C89A6CC0F82CF62,
        GROUP_NAME,
        "count_rust_cfnetwork_11_0_100_7c89a6cc0f82cf62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c89a6cc0f82cf62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c89a6cc0f82cf62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c89a6cc0f82cf62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c89a6cc0f82cf62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c89a6cc0f82cf62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c89a6cc0f82cf62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c89a6cc0f82cf62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c89a6cc0f82cf62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c89a6cc0f82cf62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c89a6cc0f82cf62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c89a6cc0f82cf62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c89a6cc0f82cf62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c89a6cc0f82cf62)]
    fn reference_7c89a6cc0f82cf62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c89a6cc0f82cf62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83661bc7e59dc5a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83661BC7E59DC5A9,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_83661bc7e59dc5a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83661bc7e59dc5a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83661bc7e59dc5a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83661bc7e59dc5a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83661bc7e59dc5a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83661bc7e59dc5a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83661bc7e59dc5a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83661bc7e59dc5a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83661bc7e59dc5a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83661bc7e59dc5a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83661bc7e59dc5a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83661bc7e59dc5a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83661bc7e59dc5a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83661bc7e59dc5a9)]
    fn rust_83661bc7e59dc5a9(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83661bc7e59dc5a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83661bc7e59dc5a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83661BC7E59DC5A9,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_83661bc7e59dc5a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83661bc7e59dc5a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83661bc7e59dc5a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83661bc7e59dc5a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83661bc7e59dc5a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83661bc7e59dc5a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83661bc7e59dc5a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83661bc7e59dc5a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83661bc7e59dc5a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83661bc7e59dc5a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83661bc7e59dc5a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83661bc7e59dc5a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83661bc7e59dc5a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83661bc7e59dc5a9)]
    fn reference_83661bc7e59dc5a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83661bc7e59dc5a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9544691d3a011828(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9544691D3A011828,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_9544691d3a011828"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9544691d3a011828)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9544691d3a011828)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9544691d3a011828)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9544691d3a011828)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9544691d3a011828)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9544691d3a011828)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9544691d3a011828)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9544691d3a011828)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9544691d3a011828)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9544691d3a011828)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9544691d3a011828)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9544691d3a011828)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9544691d3a011828)]
    fn rust_9544691d3a011828(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9544691d3a011828"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9544691d3a011828(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9544691D3A011828,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_9544691d3a011828"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9544691d3a011828)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9544691d3a011828)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9544691d3a011828)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9544691d3a011828)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9544691d3a011828)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9544691d3a011828)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9544691d3a011828)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9544691d3a011828)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9544691d3a011828)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9544691d3a011828)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9544691d3a011828)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9544691d3a011828)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9544691d3a011828)]
    fn reference_9544691d3a011828(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9544691d3a011828"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9aaab3af21dd338b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AAAB3AF21DD338B,
        GROUP_NAME,
        "count_rust_cfnetwork_11_0_100_9aaab3af21dd338b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9aaab3af21dd338b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9aaab3af21dd338b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9aaab3af21dd338b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9aaab3af21dd338b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9aaab3af21dd338b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9aaab3af21dd338b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9aaab3af21dd338b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9aaab3af21dd338b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9aaab3af21dd338b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9aaab3af21dd338b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9aaab3af21dd338b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9aaab3af21dd338b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9aaab3af21dd338b)]
    fn rust_9aaab3af21dd338b(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9aaab3af21dd338b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9aaab3af21dd338b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AAAB3AF21DD338B,
        GROUP_NAME,
        "count_rust_cfnetwork_11_0_100_9aaab3af21dd338b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9aaab3af21dd338b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9aaab3af21dd338b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9aaab3af21dd338b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9aaab3af21dd338b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9aaab3af21dd338b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9aaab3af21dd338b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9aaab3af21dd338b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9aaab3af21dd338b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9aaab3af21dd338b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9aaab3af21dd338b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9aaab3af21dd338b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9aaab3af21dd338b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9aaab3af21dd338b)]
    fn reference_9aaab3af21dd338b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9aaab3af21dd338b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b65fc3f58a0767b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B65FC3F58A0767B,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_9b65fc3f58a0767b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b65fc3f58a0767b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b65fc3f58a0767b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b65fc3f58a0767b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b65fc3f58a0767b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b65fc3f58a0767b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b65fc3f58a0767b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b65fc3f58a0767b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b65fc3f58a0767b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b65fc3f58a0767b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b65fc3f58a0767b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b65fc3f58a0767b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b65fc3f58a0767b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b65fc3f58a0767b)]
    fn rust_9b65fc3f58a0767b(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b65fc3f58a0767b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b65fc3f58a0767b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B65FC3F58A0767B,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_9b65fc3f58a0767b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b65fc3f58a0767b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b65fc3f58a0767b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b65fc3f58a0767b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b65fc3f58a0767b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b65fc3f58a0767b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b65fc3f58a0767b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b65fc3f58a0767b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b65fc3f58a0767b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b65fc3f58a0767b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b65fc3f58a0767b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b65fc3f58a0767b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b65fc3f58a0767b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b65fc3f58a0767b)]
    fn reference_9b65fc3f58a0767b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b65fc3f58a0767b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a05c876f6126c981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A05C876F6126C981,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_a05c876f6126c981"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a05c876f6126c981)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a05c876f6126c981)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a05c876f6126c981)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a05c876f6126c981)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a05c876f6126c981)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a05c876f6126c981)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a05c876f6126c981)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a05c876f6126c981)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a05c876f6126c981)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a05c876f6126c981)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a05c876f6126c981)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a05c876f6126c981)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a05c876f6126c981)]
    fn rust_a05c876f6126c981(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a05c876f6126c981"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a05c876f6126c981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A05C876F6126C981,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_a05c876f6126c981"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a05c876f6126c981)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a05c876f6126c981)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a05c876f6126c981)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a05c876f6126c981)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a05c876f6126c981)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a05c876f6126c981)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a05c876f6126c981)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a05c876f6126c981)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a05c876f6126c981)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a05c876f6126c981)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a05c876f6126c981)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a05c876f6126c981)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a05c876f6126c981)]
    fn reference_a05c876f6126c981(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a05c876f6126c981"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a97aa5eea8b62b53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A97AA5EEA8B62B53,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_a97aa5eea8b62b53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a97aa5eea8b62b53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a97aa5eea8b62b53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a97aa5eea8b62b53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a97aa5eea8b62b53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a97aa5eea8b62b53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a97aa5eea8b62b53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a97aa5eea8b62b53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a97aa5eea8b62b53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a97aa5eea8b62b53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a97aa5eea8b62b53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a97aa5eea8b62b53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a97aa5eea8b62b53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a97aa5eea8b62b53)]
    fn rust_a97aa5eea8b62b53(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a97aa5eea8b62b53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a97aa5eea8b62b53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A97AA5EEA8B62B53,
        GROUP_NAME,
        "count_rust_cfnetwork_13_0_100_a97aa5eea8b62b53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a97aa5eea8b62b53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a97aa5eea8b62b53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a97aa5eea8b62b53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a97aa5eea8b62b53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a97aa5eea8b62b53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a97aa5eea8b62b53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a97aa5eea8b62b53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a97aa5eea8b62b53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a97aa5eea8b62b53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a97aa5eea8b62b53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a97aa5eea8b62b53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a97aa5eea8b62b53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a97aa5eea8b62b53)]
    fn reference_a97aa5eea8b62b53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a97aa5eea8b62b53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_adbcdab67fead9a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADBCDAB67FEAD9A5,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_adbcdab67fead9a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_adbcdab67fead9a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_adbcdab67fead9a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_adbcdab67fead9a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_adbcdab67fead9a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_adbcdab67fead9a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_adbcdab67fead9a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_adbcdab67fead9a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_adbcdab67fead9a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_adbcdab67fead9a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_adbcdab67fead9a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_adbcdab67fead9a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_adbcdab67fead9a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_adbcdab67fead9a5)]
    fn rust_adbcdab67fead9a5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_adbcdab67fead9a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adbcdab67fead9a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADBCDAB67FEAD9A5,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_adbcdab67fead9a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adbcdab67fead9a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adbcdab67fead9a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adbcdab67fead9a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adbcdab67fead9a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adbcdab67fead9a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adbcdab67fead9a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adbcdab67fead9a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adbcdab67fead9a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adbcdab67fead9a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adbcdab67fead9a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adbcdab67fead9a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adbcdab67fead9a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adbcdab67fead9a5)]
    fn reference_adbcdab67fead9a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adbcdab67fead9a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af3331dbaee33e8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF3331DBAEE33E8F,
        GROUP_NAME,
        "count_rust_cfnetwork_12_0_100_af3331dbaee33e8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af3331dbaee33e8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af3331dbaee33e8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af3331dbaee33e8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af3331dbaee33e8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af3331dbaee33e8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af3331dbaee33e8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af3331dbaee33e8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af3331dbaee33e8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af3331dbaee33e8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af3331dbaee33e8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af3331dbaee33e8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af3331dbaee33e8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af3331dbaee33e8f)]
    fn rust_af3331dbaee33e8f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af3331dbaee33e8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af3331dbaee33e8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF3331DBAEE33E8F,
        GROUP_NAME,
        "count_rust_cfnetwork_12_0_100_af3331dbaee33e8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af3331dbaee33e8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af3331dbaee33e8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af3331dbaee33e8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af3331dbaee33e8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af3331dbaee33e8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af3331dbaee33e8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af3331dbaee33e8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af3331dbaee33e8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af3331dbaee33e8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af3331dbaee33e8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af3331dbaee33e8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af3331dbaee33e8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af3331dbaee33e8f)]
    fn reference_af3331dbaee33e8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af3331dbaee33e8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8333bb0c1203471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8333BB0C1203471,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_b8333bb0c1203471"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8333bb0c1203471)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8333bb0c1203471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8333bb0c1203471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8333bb0c1203471)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8333bb0c1203471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8333bb0c1203471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8333bb0c1203471)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8333bb0c1203471)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8333bb0c1203471)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8333bb0c1203471)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8333bb0c1203471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8333bb0c1203471)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8333bb0c1203471)]
    fn rust_b8333bb0c1203471(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8333bb0c1203471"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8333bb0c1203471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8333BB0C1203471,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_b8333bb0c1203471"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8333bb0c1203471)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8333bb0c1203471)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8333bb0c1203471)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8333bb0c1203471)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8333bb0c1203471)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8333bb0c1203471)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8333bb0c1203471)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8333bb0c1203471)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8333bb0c1203471)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8333bb0c1203471)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8333bb0c1203471)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8333bb0c1203471)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8333bb0c1203471)]
    fn reference_b8333bb0c1203471(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8333bb0c1203471"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b99731587b3ade75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B99731587B3ADE75,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_b99731587b3ade75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b99731587b3ade75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b99731587b3ade75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b99731587b3ade75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b99731587b3ade75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b99731587b3ade75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b99731587b3ade75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b99731587b3ade75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b99731587b3ade75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b99731587b3ade75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b99731587b3ade75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b99731587b3ade75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b99731587b3ade75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b99731587b3ade75)]
    fn rust_b99731587b3ade75(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b99731587b3ade75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b99731587b3ade75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B99731587B3ADE75,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_b99731587b3ade75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b99731587b3ade75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b99731587b3ade75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b99731587b3ade75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b99731587b3ade75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b99731587b3ade75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b99731587b3ade75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b99731587b3ade75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b99731587b3ade75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b99731587b3ade75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b99731587b3ade75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b99731587b3ade75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b99731587b3ade75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b99731587b3ade75)]
    fn reference_b99731587b3ade75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b99731587b3ade75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd34ab22785a7a36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD34AB22785A7A36,
        GROUP_NAME,
        "count_rust_cfnetwork_12_0_100_bd34ab22785a7a36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd34ab22785a7a36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd34ab22785a7a36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd34ab22785a7a36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd34ab22785a7a36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd34ab22785a7a36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd34ab22785a7a36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd34ab22785a7a36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd34ab22785a7a36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd34ab22785a7a36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd34ab22785a7a36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd34ab22785a7a36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd34ab22785a7a36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd34ab22785a7a36)]
    fn rust_bd34ab22785a7a36(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd34ab22785a7a36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd34ab22785a7a36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD34AB22785A7A36,
        GROUP_NAME,
        "count_rust_cfnetwork_12_0_100_bd34ab22785a7a36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd34ab22785a7a36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd34ab22785a7a36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd34ab22785a7a36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd34ab22785a7a36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd34ab22785a7a36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd34ab22785a7a36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd34ab22785a7a36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd34ab22785a7a36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd34ab22785a7a36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd34ab22785a7a36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd34ab22785a7a36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd34ab22785a7a36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd34ab22785a7a36)]
    fn reference_bd34ab22785a7a36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd34ab22785a7a36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cefcb49300235cbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEFCB49300235CBC,
        GROUP_NAME,
        "count_rust_cfnetwork_12_0_100_cefcb49300235cbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cefcb49300235cbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cefcb49300235cbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cefcb49300235cbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cefcb49300235cbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cefcb49300235cbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cefcb49300235cbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cefcb49300235cbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cefcb49300235cbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cefcb49300235cbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cefcb49300235cbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cefcb49300235cbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cefcb49300235cbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cefcb49300235cbc)]
    fn rust_cefcb49300235cbc(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cefcb49300235cbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cefcb49300235cbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEFCB49300235CBC,
        GROUP_NAME,
        "count_rust_cfnetwork_12_0_100_cefcb49300235cbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cefcb49300235cbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cefcb49300235cbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cefcb49300235cbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cefcb49300235cbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cefcb49300235cbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cefcb49300235cbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cefcb49300235cbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cefcb49300235cbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cefcb49300235cbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cefcb49300235cbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cefcb49300235cbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cefcb49300235cbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cefcb49300235cbc)]
    fn reference_cefcb49300235cbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cefcb49300235cbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df29ced63c5ecf88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF29CED63C5ECF88,
        GROUP_NAME,
        "count_rust_cfnetwork_12_0_100_df29ced63c5ecf88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df29ced63c5ecf88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df29ced63c5ecf88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df29ced63c5ecf88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df29ced63c5ecf88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df29ced63c5ecf88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df29ced63c5ecf88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df29ced63c5ecf88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df29ced63c5ecf88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df29ced63c5ecf88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df29ced63c5ecf88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df29ced63c5ecf88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df29ced63c5ecf88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df29ced63c5ecf88)]
    fn rust_df29ced63c5ecf88(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df29ced63c5ecf88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df29ced63c5ecf88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF29CED63C5ECF88,
        GROUP_NAME,
        "count_rust_cfnetwork_12_0_100_df29ced63c5ecf88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df29ced63c5ecf88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df29ced63c5ecf88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df29ced63c5ecf88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df29ced63c5ecf88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df29ced63c5ecf88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df29ced63c5ecf88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df29ced63c5ecf88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df29ced63c5ecf88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df29ced63c5ecf88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df29ced63c5ecf88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df29ced63c5ecf88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df29ced63c5ecf88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df29ced63c5ecf88)]
    fn reference_df29ced63c5ecf88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df29ced63c5ecf88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec966ecd53c6c5c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC966ECD53C6C5C9,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_ec966ecd53c6c5c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec966ecd53c6c5c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec966ecd53c6c5c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec966ecd53c6c5c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec966ecd53c6c5c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec966ecd53c6c5c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec966ecd53c6c5c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec966ecd53c6c5c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec966ecd53c6c5c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec966ecd53c6c5c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec966ecd53c6c5c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec966ecd53c6c5c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec966ecd53c6c5c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec966ecd53c6c5c9)]
    fn rust_ec966ecd53c6c5c9(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec966ecd53c6c5c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec966ecd53c6c5c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC966ECD53C6C5C9,
        GROUP_NAME,
        "count_rust_cfnetwork_9_0_100_ec966ecd53c6c5c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec966ecd53c6c5c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec966ecd53c6c5c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec966ecd53c6c5c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec966ecd53c6c5c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec966ecd53c6c5c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec966ecd53c6c5c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec966ecd53c6c5c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec966ecd53c6c5c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec966ecd53c6c5c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec966ecd53c6c5c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec966ecd53c6c5c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec966ecd53c6c5c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec966ecd53c6c5c9)]
    fn reference_ec966ecd53c6c5c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec966ecd53c6c5c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51e25a421afb4d82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51E25A421AFB4D82,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_51e25a421afb4d82"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51e25a421afb4d82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51e25a421afb4d82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51e25a421afb4d82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51e25a421afb4d82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51e25a421afb4d82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51e25a421afb4d82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51e25a421afb4d82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51e25a421afb4d82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51e25a421afb4d82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51e25a421afb4d82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51e25a421afb4d82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51e25a421afb4d82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51e25a421afb4d82)]
    fn rust_51e25a421afb4d82(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51e25a421afb4d82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51e25a421afb4d82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51E25A421AFB4D82,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_51e25a421afb4d82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51e25a421afb4d82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51e25a421afb4d82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51e25a421afb4d82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51e25a421afb4d82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51e25a421afb4d82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51e25a421afb4d82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51e25a421afb4d82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51e25a421afb4d82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51e25a421afb4d82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51e25a421afb4d82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51e25a421afb4d82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51e25a421afb4d82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51e25a421afb4d82)]
    fn reference_51e25a421afb4d82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51e25a421afb4d82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_655f322cede51cf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_655F322CEDE51CF2,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_655f322cede51cf2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_655f322cede51cf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_655f322cede51cf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_655f322cede51cf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_655f322cede51cf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_655f322cede51cf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_655f322cede51cf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_655f322cede51cf2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_655f322cede51cf2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_655f322cede51cf2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_655f322cede51cf2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_655f322cede51cf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_655f322cede51cf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_655f322cede51cf2)]
    fn rust_655f322cede51cf2(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_655f322cede51cf2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_655f322cede51cf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_655F322CEDE51CF2,
        GROUP_NAME,
        "count_rust_cfnetwork_8_0_100_655f322cede51cf2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_655f322cede51cf2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_655f322cede51cf2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_655f322cede51cf2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_655f322cede51cf2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_655f322cede51cf2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_655f322cede51cf2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_655f322cede51cf2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_655f322cede51cf2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_655f322cede51cf2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_655f322cede51cf2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_655f322cede51cf2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_655f322cede51cf2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_655f322cede51cf2)]
    fn reference_655f322cede51cf2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_655f322cede51cf2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcceb55e02d337bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCCEB55E02D337BB,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_bcceb55e02d337bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcceb55e02d337bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcceb55e02d337bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcceb55e02d337bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcceb55e02d337bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcceb55e02d337bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcceb55e02d337bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcceb55e02d337bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcceb55e02d337bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcceb55e02d337bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcceb55e02d337bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcceb55e02d337bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcceb55e02d337bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcceb55e02d337bb)]
    fn rust_bcceb55e02d337bb(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcceb55e02d337bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcceb55e02d337bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCCEB55E02D337BB,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_bcceb55e02d337bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcceb55e02d337bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcceb55e02d337bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcceb55e02d337bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcceb55e02d337bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcceb55e02d337bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcceb55e02d337bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcceb55e02d337bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcceb55e02d337bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcceb55e02d337bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcceb55e02d337bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcceb55e02d337bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcceb55e02d337bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcceb55e02d337bb)]
    fn reference_bcceb55e02d337bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcceb55e02d337bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad4520041abdb6e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD4520041ABDB6E9,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_ad4520041abdb6e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad4520041abdb6e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad4520041abdb6e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad4520041abdb6e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad4520041abdb6e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad4520041abdb6e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad4520041abdb6e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad4520041abdb6e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad4520041abdb6e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad4520041abdb6e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad4520041abdb6e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad4520041abdb6e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad4520041abdb6e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad4520041abdb6e9)]
    fn rust_ad4520041abdb6e9(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad4520041abdb6e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad4520041abdb6e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD4520041ABDB6E9,
        GROUP_NAME,
        "count_rust_cfnetwork_0_100_darwin_ad4520041abdb6e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad4520041abdb6e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad4520041abdb6e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad4520041abdb6e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad4520041abdb6e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad4520041abdb6e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad4520041abdb6e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad4520041abdb6e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad4520041abdb6e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad4520041abdb6e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad4520041abdb6e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad4520041abdb6e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad4520041abdb6e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad4520041abdb6e9)]
    fn reference_ad4520041abdb6e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad4520041abdb6e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a27ed7f8ebe995eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A27ED7F8EBE995EB,
        GROUP_NAME,
        "count_rust_declare_s_s_a27ed7f8ebe995eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a27ed7f8ebe995eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a27ed7f8ebe995eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a27ed7f8ebe995eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a27ed7f8ebe995eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a27ed7f8ebe995eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a27ed7f8ebe995eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a27ed7f8ebe995eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a27ed7f8ebe995eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a27ed7f8ebe995eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a27ed7f8ebe995eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a27ed7f8ebe995eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a27ed7f8ebe995eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a27ed7f8ebe995eb)]
    fn rust_a27ed7f8ebe995eb(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a27ed7f8ebe995eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a27ed7f8ebe995eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A27ED7F8EBE995EB,
        GROUP_NAME,
        "count_rust_declare_s_s_a27ed7f8ebe995eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a27ed7f8ebe995eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a27ed7f8ebe995eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a27ed7f8ebe995eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a27ed7f8ebe995eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a27ed7f8ebe995eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a27ed7f8ebe995eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a27ed7f8ebe995eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a27ed7f8ebe995eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a27ed7f8ebe995eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a27ed7f8ebe995eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a27ed7f8ebe995eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a27ed7f8ebe995eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a27ed7f8ebe995eb)]
    fn reference_a27ed7f8ebe995eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a27ed7f8ebe995eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1abb7034d892973b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1ABB7034D892973B,
        GROUP_NAME,
        "count_rust_metadata_s_0_3_1abb7034d892973b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1abb7034d892973b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1abb7034d892973b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1abb7034d892973b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1abb7034d892973b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1abb7034d892973b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1abb7034d892973b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1abb7034d892973b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1abb7034d892973b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1abb7034d892973b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1abb7034d892973b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1abb7034d892973b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1abb7034d892973b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1abb7034d892973b)]
    fn rust_1abb7034d892973b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1abb7034d892973b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1abb7034d892973b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1ABB7034D892973B,
        GROUP_NAME,
        "count_rust_metadata_s_0_3_1abb7034d892973b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1abb7034d892973b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1abb7034d892973b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1abb7034d892973b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1abb7034d892973b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1abb7034d892973b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1abb7034d892973b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1abb7034d892973b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1abb7034d892973b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1abb7034d892973b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1abb7034d892973b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1abb7034d892973b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1abb7034d892973b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1abb7034d892973b)]
    fn reference_1abb7034d892973b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1abb7034d892973b"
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
                criterion::BenchmarkId::new(RUST_498195D070BAD4C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_498195d070bad4c8(regime);
                    bencher.iter(|| rust_498195d070bad4c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_498195D070BAD4C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_498195d070bad4c8(regime);
                    bencher.iter(|| reference_498195d070bad4c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49E50BA2C31537B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49e50ba2c31537b3(regime);
                    bencher.iter(|| rust_49e50ba2c31537b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49E50BA2C31537B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49e50ba2c31537b3(regime);
                    bencher.iter(|| reference_49e50ba2c31537b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B66142FDABE427A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b66142fdabe427a(regime);
                    bencher.iter(|| rust_4b66142fdabe427a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B66142FDABE427A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b66142fdabe427a(regime);
                    bencher.iter(|| reference_4b66142fdabe427a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B90D48BF1B7DEA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b90d48bf1b7dea2(regime);
                    bencher.iter(|| rust_4b90d48bf1b7dea2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B90D48BF1B7DEA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b90d48bf1b7dea2(regime);
                    bencher.iter(|| reference_4b90d48bf1b7dea2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_503CBD062977EFE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_503cbd062977efe7(regime);
                    bencher.iter(|| rust_503cbd062977efe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_503CBD062977EFE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_503cbd062977efe7(regime);
                    bencher.iter(|| reference_503cbd062977efe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_567EAB594A4C97A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_567eab594a4c97a0(regime);
                    bencher.iter(|| rust_567eab594a4c97a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_567EAB594A4C97A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_567eab594a4c97a0(regime);
                    bencher.iter(|| reference_567eab594a4c97a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63084CFFD5D291A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63084cffd5d291a3(regime);
                    bencher.iter(|| rust_63084cffd5d291a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63084CFFD5D291A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63084cffd5d291a3(regime);
                    bencher.iter(|| reference_63084cffd5d291a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68A39155E0484B92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68a39155e0484b92(regime);
                    bencher.iter(|| rust_68a39155e0484b92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68A39155E0484B92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68a39155e0484b92(regime);
                    bencher.iter(|| reference_68a39155e0484b92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DF0B4585D2455D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6df0b4585d2455d6(regime);
                    bencher.iter(|| rust_6df0b4585d2455d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DF0B4585D2455D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6df0b4585d2455d6(regime);
                    bencher.iter(|| reference_6df0b4585d2455d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_718A7EB2B4B9B2F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_718a7eb2b4b9b2f4(regime);
                    bencher.iter(|| rust_718a7eb2b4b9b2f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_718A7EB2B4B9B2F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_718a7eb2b4b9b2f4(regime);
                    bencher.iter(|| reference_718a7eb2b4b9b2f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_776A59B4640D3C41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_776a59b4640d3c41(regime);
                    bencher.iter(|| rust_776a59b4640d3c41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_776A59B4640D3C41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_776a59b4640d3c41(regime);
                    bencher.iter(|| reference_776a59b4640d3c41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C89A6CC0F82CF62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c89a6cc0f82cf62(regime);
                    bencher.iter(|| rust_7c89a6cc0f82cf62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C89A6CC0F82CF62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c89a6cc0f82cf62(regime);
                    bencher.iter(|| reference_7c89a6cc0f82cf62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83661BC7E59DC5A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83661bc7e59dc5a9(regime);
                    bencher.iter(|| rust_83661bc7e59dc5a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83661BC7E59DC5A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83661bc7e59dc5a9(regime);
                    bencher.iter(|| reference_83661bc7e59dc5a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9544691D3A011828.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9544691d3a011828(regime);
                    bencher.iter(|| rust_9544691d3a011828(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9544691D3A011828.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9544691d3a011828(regime);
                    bencher.iter(|| reference_9544691d3a011828(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AAAB3AF21DD338B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9aaab3af21dd338b(regime);
                    bencher.iter(|| rust_9aaab3af21dd338b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AAAB3AF21DD338B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9aaab3af21dd338b(regime);
                    bencher.iter(|| reference_9aaab3af21dd338b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B65FC3F58A0767B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b65fc3f58a0767b(regime);
                    bencher.iter(|| rust_9b65fc3f58a0767b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B65FC3F58A0767B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b65fc3f58a0767b(regime);
                    bencher.iter(|| reference_9b65fc3f58a0767b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A05C876F6126C981.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a05c876f6126c981(regime);
                    bencher.iter(|| rust_a05c876f6126c981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A05C876F6126C981.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a05c876f6126c981(regime);
                    bencher.iter(|| reference_a05c876f6126c981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A97AA5EEA8B62B53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a97aa5eea8b62b53(regime);
                    bencher.iter(|| rust_a97aa5eea8b62b53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A97AA5EEA8B62B53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a97aa5eea8b62b53(regime);
                    bencher.iter(|| reference_a97aa5eea8b62b53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADBCDAB67FEAD9A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_adbcdab67fead9a5(regime);
                    bencher.iter(|| rust_adbcdab67fead9a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADBCDAB67FEAD9A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adbcdab67fead9a5(regime);
                    bencher.iter(|| reference_adbcdab67fead9a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF3331DBAEE33E8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af3331dbaee33e8f(regime);
                    bencher.iter(|| rust_af3331dbaee33e8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF3331DBAEE33E8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af3331dbaee33e8f(regime);
                    bencher.iter(|| reference_af3331dbaee33e8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8333BB0C1203471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8333bb0c1203471(regime);
                    bencher.iter(|| rust_b8333bb0c1203471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8333BB0C1203471.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8333bb0c1203471(regime);
                    bencher.iter(|| reference_b8333bb0c1203471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B99731587B3ADE75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b99731587b3ade75(regime);
                    bencher.iter(|| rust_b99731587b3ade75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B99731587B3ADE75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b99731587b3ade75(regime);
                    bencher.iter(|| reference_b99731587b3ade75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD34AB22785A7A36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd34ab22785a7a36(regime);
                    bencher.iter(|| rust_bd34ab22785a7a36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD34AB22785A7A36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd34ab22785a7a36(regime);
                    bencher.iter(|| reference_bd34ab22785a7a36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEFCB49300235CBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cefcb49300235cbc(regime);
                    bencher.iter(|| rust_cefcb49300235cbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEFCB49300235CBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cefcb49300235cbc(regime);
                    bencher.iter(|| reference_cefcb49300235cbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF29CED63C5ECF88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df29ced63c5ecf88(regime);
                    bencher.iter(|| rust_df29ced63c5ecf88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF29CED63C5ECF88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df29ced63c5ecf88(regime);
                    bencher.iter(|| reference_df29ced63c5ecf88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC966ECD53C6C5C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec966ecd53c6c5c9(regime);
                    bencher.iter(|| rust_ec966ecd53c6c5c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC966ECD53C6C5C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec966ecd53c6c5c9(regime);
                    bencher.iter(|| reference_ec966ecd53c6c5c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51E25A421AFB4D82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51e25a421afb4d82(regime);
                    bencher.iter(|| rust_51e25a421afb4d82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51E25A421AFB4D82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51e25a421afb4d82(regime);
                    bencher.iter(|| reference_51e25a421afb4d82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_655F322CEDE51CF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_655f322cede51cf2(regime);
                    bencher.iter(|| rust_655f322cede51cf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_655F322CEDE51CF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_655f322cede51cf2(regime);
                    bencher.iter(|| reference_655f322cede51cf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCCEB55E02D337BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcceb55e02d337bb(regime);
                    bencher.iter(|| rust_bcceb55e02d337bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCCEB55E02D337BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcceb55e02d337bb(regime);
                    bencher.iter(|| reference_bcceb55e02d337bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD4520041ABDB6E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad4520041abdb6e9(regime);
                    bencher.iter(|| rust_ad4520041abdb6e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD4520041ABDB6E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad4520041abdb6e9(regime);
                    bencher.iter(|| reference_ad4520041abdb6e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A27ED7F8EBE995EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a27ed7f8ebe995eb(regime);
                    bencher.iter(|| rust_a27ed7f8ebe995eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A27ED7F8EBE995EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a27ed7f8ebe995eb(regime);
                    bencher.iter(|| reference_a27ed7f8ebe995eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1ABB7034D892973B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1abb7034d892973b(regime);
                    bencher.iter(|| rust_1abb7034d892973b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1ABB7034D892973B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1abb7034d892973b(regime);
                    bencher.iter(|| reference_1abb7034d892973b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_498195D070BAD4C8 , REFERENCE_498195D070BAD4C8 , RUST_49E50BA2C31537B3 , REFERENCE_49E50BA2C31537B3 , RUST_4B66142FDABE427A , REFERENCE_4B66142FDABE427A , RUST_4B90D48BF1B7DEA2 , REFERENCE_4B90D48BF1B7DEA2 , RUST_503CBD062977EFE7 , REFERENCE_503CBD062977EFE7 , RUST_567EAB594A4C97A0 , REFERENCE_567EAB594A4C97A0 , RUST_63084CFFD5D291A3 , REFERENCE_63084CFFD5D291A3 , RUST_68A39155E0484B92 , REFERENCE_68A39155E0484B92 , RUST_6DF0B4585D2455D6 , REFERENCE_6DF0B4585D2455D6 , RUST_718A7EB2B4B9B2F4 , REFERENCE_718A7EB2B4B9B2F4 , RUST_776A59B4640D3C41 , REFERENCE_776A59B4640D3C41 , RUST_7C89A6CC0F82CF62 , REFERENCE_7C89A6CC0F82CF62 , RUST_83661BC7E59DC5A9 , REFERENCE_83661BC7E59DC5A9 , RUST_9544691D3A011828 , REFERENCE_9544691D3A011828 , RUST_9AAAB3AF21DD338B , REFERENCE_9AAAB3AF21DD338B , RUST_9B65FC3F58A0767B , REFERENCE_9B65FC3F58A0767B , RUST_A05C876F6126C981 , REFERENCE_A05C876F6126C981 , RUST_A97AA5EEA8B62B53 , REFERENCE_A97AA5EEA8B62B53 , RUST_ADBCDAB67FEAD9A5 , REFERENCE_ADBCDAB67FEAD9A5 , RUST_AF3331DBAEE33E8F , REFERENCE_AF3331DBAEE33E8F , RUST_B8333BB0C1203471 , REFERENCE_B8333BB0C1203471 , RUST_B99731587B3ADE75 , REFERENCE_B99731587B3ADE75 , RUST_BD34AB22785A7A36 , REFERENCE_BD34AB22785A7A36 , RUST_CEFCB49300235CBC , REFERENCE_CEFCB49300235CBC , RUST_DF29CED63C5ECF88 , REFERENCE_DF29CED63C5ECF88 , RUST_EC966ECD53C6C5C9 , REFERENCE_EC966ECD53C6C5C9 , RUST_51E25A421AFB4D82 , REFERENCE_51E25A421AFB4D82 , RUST_655F322CEDE51CF2 , REFERENCE_655F322CEDE51CF2 , RUST_BCCEB55E02D337BB , REFERENCE_BCCEB55E02D337BB , RUST_AD4520041ABDB6E9 , REFERENCE_AD4520041ABDB6E9 , RUST_A27ED7F8EBE995EB , REFERENCE_A27ED7F8EBE995EB , RUST_1ABB7034D892973B , REFERENCE_1ABB7034D892973B] , } , } ,);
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
