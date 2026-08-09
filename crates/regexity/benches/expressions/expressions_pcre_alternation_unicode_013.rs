//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_013";
regexity::regex!(
    Native0,
    "; {0,2}(TA\\-\\d{4})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "; {0,2}(TA\\-\\d{4})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "; {0,2}(FWS\\d{3}[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "; {0,2}(FWS\\d{3}[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}(ST\\d{4}.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}(ST\\d{4}.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "; {0,2}(P\\d{3}|P\\d{3}\\(Funbook\\)) Build",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "; {0,2}(P\\d{3}|P\\d{3}\\(Funbook\\)) Build",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "; {0,2}(JC-[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "; {0,2}(JC-[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "; {0,2}(myTab[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "; {0,2}(myTab[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "; {0,2}(IBAK\\-[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "; {0,2}(IBAK\\-[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "; {0,2}(SK\\-.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "; {0,2}(SK\\-.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "; {0,2}(GTablet.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "; {0,2}(GTablet.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "; {0,2}(IQ.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "; {0,2}(IQ.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; {0,2}(G[^F]?FIVE) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "; {0,2}(G[^F]?FIVE) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "; {0,2}(TAGI[ ]?)(MID) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "; {0,2}(TAGI[ ]?)(MID) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "; {0,2}(Q\\-?[Mm]obile)[ _\\-](S[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "; {0,2}(Q\\-?[Mm]obile)[ _\\-](S[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "; {0,2}(Q\\-?[Mm]obile)[_ ](A[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "; {0,2}(Q\\-?[Mm]obile)[_ ](A[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "; {0,2}(MID-?\\d{4}C[EM])(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "; {0,2}(MID-?\\d{4}C[EM])(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "; {0,2}(NABI2?-)([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "; {0,2}(NABI2?-)([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "; {0,2}(SP[T]?\\-\\d{2}[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "; {0,2}(SP[T]?\\-\\d{2}[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "; {0,2}(TOUCH\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "; {0,2}(TOUCH\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "; {0,2}(N\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "; {0,2}(N\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "; {0,2}(P\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "; {0,2}(P\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "; {0,2}(L\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "; {0,2}(L\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "; {0,2}(SO\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "; {0,2}(SO\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}(HT\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; {0,2}(HT\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "; {0,2}(SC\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "; {0,2}(SC\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "; {0,2}(SH\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "; {0,2}(SH\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "; {0,2}(F\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "; {0,2}(F\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}(q\\d0{2,3}[a-z]?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}(q\\d0{2,3}[a-z]?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}(MW(?:0[789]|10)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}(MW(?:0[789]|10)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "; {0,2}(T-(?:07|[^0]\\d)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "; {0,2}(T-(?:07|[^0]\\d)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "; {0,2}(Idea(?:Tab|pad)) ?([^;/]{1,100}) Build",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "; {0,2}(Idea(?:Tab|pad)) ?([^;/]{1,100}) Build",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "; {0,2}(i-(?:style|note)[^/]{0,10})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "; {0,2}(i-(?:style|note)[^/]{0,10})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "; {0,2}(Galaxy(?: Ace| Nexus| S ?II+|Nexus S| with MCR 1.2| Mini Plus 4G|)) Build/",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "; {0,2}(Galaxy(?: Ace| Nexus| S ?II+|Nexus S| with MCR 1.2| Mini Plus 4G|)) Build/",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4085usize,
        id: "c7e478fda0d953d4",
        pattern: "; {0,2}(TA\\-\\d{4})(?: Build|\\) AppleWebKit)",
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
        index: 3921usize,
        id: "25852d9e29b5aa3c",
        pattern: "; {0,2}(FWS\\d{3}[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4064usize,
        id: "c00f9a0393950d50",
        pattern: "; {0,2}(ST\\d{4}.{0,200}?)(?: Build|\\) AppleWebKit)",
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
        index: 4037usize,
        id: "a1ec6d894e5854aa",
        pattern: "; {0,2}(P\\d{3}|P\\d{3}\\(Funbook\\)) Build",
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
        index: 3978usize,
        id: "3500840e57bea598",
        pattern: "; {0,2}(JC-[^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 4143usize,
        id: "bc5132d8a359bf3b",
        pattern: "; {0,2}(myTab[^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 3947usize,
        id: "d77d14eff1f91486",
        pattern: "; {0,2}(IBAK\\-[^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 4058usize,
        id: "93deb64b0653851a",
        pattern: "; {0,2}(SK\\-.{0,200}?)(?: Build|\\) AppleWebKit)",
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
        index: 3931usize,
        id: "9ecc5f7d0a4031b6",
        pattern: "; {0,2}(GTablet.{0,200}?)(?: Build|\\) AppleWebKit)",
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
        index: 3953usize,
        id: "ac89535abaee318b",
        pattern: "; {0,2}(IQ.{0,200}?)(?: Build|\\) AppleWebKit)",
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
        index: 3932usize,
        id: "bb33b662fe96f8a4",
        pattern: "; {0,2}(G[^F]?FIVE) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4083usize,
        id: "e6a4fa7be60f5e8a",
        pattern: "; {0,2}(TAGI[ ]?)(MID) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4041usize,
        id: "3c8f3b83abf02835",
        pattern: "; {0,2}(Q\\-?[Mm]obile)[ _\\-](S[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4042usize,
        id: "9223fd156a3e4f0e",
        pattern: "; {0,2}(Q\\-?[Mm]obile)[_ ](A[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3996usize,
        id: "3d425466fb67db7d",
        pattern: "; {0,2}(MID-?\\d{4}C[EM])(?: Build|\\) AppleWebKit)",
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
        index: 4016usize,
        id: "bcd2010e23bc04ce",
        pattern: "; {0,2}(NABI2?-)([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4062usize,
        id: "150e9d7b9bd7c6ef",
        pattern: "; {0,2}(SP[T]?\\-\\d{2}[^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 4091usize,
        id: "05fd8a47e8daa63a",
        pattern: "; {0,2}(TOUCH\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4021usize,
        id: "62381740a4448210",
        pattern: "; {0,2}(N\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4036usize,
        id: "8fcf01e772700ac6",
        pattern: "; {0,2}(P\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3986usize,
        id: "96b70edb875a38b2",
        pattern: "; {0,2}(L\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4060usize,
        id: "9d792584d50505b8",
        pattern: "; {0,2}(SO\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3942usize,
        id: "a2852896340993be",
        pattern: "; {0,2}(HT\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4051usize,
        id: "b35f068d97bc90cc",
        pattern: "; {0,2}(SC\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4056usize,
        id: "f8ab3b3d79eef513",
        pattern: "; {0,2}(SH\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3923usize,
        id: "ff310f10f4e9dc18",
        pattern: "; {0,2}(F\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4146usize,
        id: "e6699936118ae365",
        pattern: "; {0,2}(q\\d0{2,3}[a-z]?)(?: Build|\\) AppleWebKit)",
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
        index: 4004usize,
        id: "64eb36012a6378f0",
        pattern: "; {0,2}(MW(?:0[789]|10)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4071usize,
        id: "cd4912221b5460cf",
        pattern: "; {0,2}(T-(?:07|[^0]\\d)[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3973usize,
        id: "e950c689bef004c0",
        pattern: "; {0,2}(Idea(?:Tab|pad)) ?([^;/]{1,100}) Build",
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
        index: 4137usize,
        id: "da59746243714eaf",
        pattern: "; {0,2}(i-(?:style|note)[^/]{0,10})(?: Build|\\) AppleWebKit)",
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
        index: 3933usize,
        id: "066779a200287d72",
        pattern: "; {0,2}(Galaxy(?: Ace| Nexus| S ?II+|Nexus S| with MCR 1.2| Mini Plus 4G|)) Build/",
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
    fn setup_native_c7e478fda0d953d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C7E478FDA0D953D4,
        GROUP_NAME,
        "count_pcre_0_2_ta_d_c7e478fda0d953d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c7e478fda0d953d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c7e478fda0d953d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c7e478fda0d953d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c7e478fda0d953d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c7e478fda0d953d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c7e478fda0d953d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c7e478fda0d953d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c7e478fda0d953d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_c7e478fda0d953d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c7e478fda0d953d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_c7e478fda0d953d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c7e478fda0d953d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c7e478fda0d953d4)]
    fn native_c7e478fda0d953d4(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c7e478fda0d953d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7e478fda0d953d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7E478FDA0D953D4,
        GROUP_NAME,
        "count_rust_0_2_ta_d_c7e478fda0d953d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7e478fda0d953d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7e478fda0d953d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7e478fda0d953d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7e478fda0d953d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7e478fda0d953d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7e478fda0d953d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7e478fda0d953d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7e478fda0d953d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7e478fda0d953d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7e478fda0d953d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7e478fda0d953d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7e478fda0d953d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7e478fda0d953d4)]
    fn rust_c7e478fda0d953d4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7e478fda0d953d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7e478fda0d953d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7E478FDA0D953D4,
        GROUP_NAME,
        "count_rust_0_2_ta_d_c7e478fda0d953d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7e478fda0d953d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7e478fda0d953d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7e478fda0d953d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7e478fda0d953d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7e478fda0d953d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7e478fda0d953d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7e478fda0d953d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7e478fda0d953d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7e478fda0d953d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7e478fda0d953d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7e478fda0d953d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7e478fda0d953d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7e478fda0d953d4)]
    fn reference_c7e478fda0d953d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7e478fda0d953d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25852d9e29b5aa3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25852D9E29B5AA3C,
        GROUP_NAME,
        "count_pcre_0_2_fws_d_25852d9e29b5aa3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25852d9e29b5aa3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25852d9e29b5aa3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25852d9e29b5aa3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25852d9e29b5aa3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25852d9e29b5aa3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25852d9e29b5aa3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25852d9e29b5aa3c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25852d9e29b5aa3c)]
    #[bench::space_run(args = (8usize), setup = setup_native_25852d9e29b5aa3c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25852d9e29b5aa3c)]
    #[bench::alternating(args = (10usize), setup = setup_native_25852d9e29b5aa3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25852d9e29b5aa3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25852d9e29b5aa3c)]
    fn native_25852d9e29b5aa3c(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25852d9e29b5aa3c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25852d9e29b5aa3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25852D9E29B5AA3C,
        GROUP_NAME,
        "count_rust_0_2_fws_d_25852d9e29b5aa3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25852d9e29b5aa3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25852d9e29b5aa3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25852d9e29b5aa3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25852d9e29b5aa3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25852d9e29b5aa3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25852d9e29b5aa3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25852d9e29b5aa3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25852d9e29b5aa3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25852d9e29b5aa3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25852d9e29b5aa3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25852d9e29b5aa3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25852d9e29b5aa3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25852d9e29b5aa3c)]
    fn rust_25852d9e29b5aa3c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25852d9e29b5aa3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25852d9e29b5aa3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25852D9E29B5AA3C,
        GROUP_NAME,
        "count_rust_0_2_fws_d_25852d9e29b5aa3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25852d9e29b5aa3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25852d9e29b5aa3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25852d9e29b5aa3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25852d9e29b5aa3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25852d9e29b5aa3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25852d9e29b5aa3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25852d9e29b5aa3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25852d9e29b5aa3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25852d9e29b5aa3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25852d9e29b5aa3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25852d9e29b5aa3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25852d9e29b5aa3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25852d9e29b5aa3c)]
    fn reference_25852d9e29b5aa3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25852d9e29b5aa3c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c00f9a0393950d50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C00F9A0393950D50,
        GROUP_NAME,
        "count_pcre_0_2_st_d_c00f9a0393950d50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c00f9a0393950d50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c00f9a0393950d50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c00f9a0393950d50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c00f9a0393950d50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c00f9a0393950d50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c00f9a0393950d50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c00f9a0393950d50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c00f9a0393950d50)]
    #[bench::space_run(args = (8usize), setup = setup_native_c00f9a0393950d50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c00f9a0393950d50)]
    #[bench::alternating(args = (10usize), setup = setup_native_c00f9a0393950d50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c00f9a0393950d50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c00f9a0393950d50)]
    fn native_c00f9a0393950d50(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c00f9a0393950d50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c00f9a0393950d50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C00F9A0393950D50,
        GROUP_NAME,
        "count_rust_0_2_st_d_c00f9a0393950d50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c00f9a0393950d50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c00f9a0393950d50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c00f9a0393950d50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c00f9a0393950d50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c00f9a0393950d50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c00f9a0393950d50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c00f9a0393950d50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c00f9a0393950d50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c00f9a0393950d50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c00f9a0393950d50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c00f9a0393950d50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c00f9a0393950d50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c00f9a0393950d50)]
    fn rust_c00f9a0393950d50(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c00f9a0393950d50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c00f9a0393950d50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C00F9A0393950D50,
        GROUP_NAME,
        "count_rust_0_2_st_d_c00f9a0393950d50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c00f9a0393950d50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c00f9a0393950d50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c00f9a0393950d50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c00f9a0393950d50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c00f9a0393950d50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c00f9a0393950d50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c00f9a0393950d50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c00f9a0393950d50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c00f9a0393950d50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c00f9a0393950d50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c00f9a0393950d50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c00f9a0393950d50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c00f9a0393950d50)]
    fn reference_c00f9a0393950d50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c00f9a0393950d50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1ec6d894e5854aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1EC6D894E5854AA,
        GROUP_NAME,
        "count_pcre_0_2_p_d_a1ec6d894e5854aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1ec6d894e5854aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1ec6d894e5854aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1ec6d894e5854aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1ec6d894e5854aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1ec6d894e5854aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1ec6d894e5854aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1ec6d894e5854aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1ec6d894e5854aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1ec6d894e5854aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1ec6d894e5854aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1ec6d894e5854aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1ec6d894e5854aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1ec6d894e5854aa)]
    fn native_a1ec6d894e5854aa(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1ec6d894e5854aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1ec6d894e5854aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1EC6D894E5854AA,
        GROUP_NAME,
        "count_rust_0_2_p_d_a1ec6d894e5854aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1ec6d894e5854aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1ec6d894e5854aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1ec6d894e5854aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1ec6d894e5854aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1ec6d894e5854aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1ec6d894e5854aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1ec6d894e5854aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1ec6d894e5854aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1ec6d894e5854aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1ec6d894e5854aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1ec6d894e5854aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1ec6d894e5854aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1ec6d894e5854aa)]
    fn rust_a1ec6d894e5854aa(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1ec6d894e5854aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1ec6d894e5854aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1EC6D894E5854AA,
        GROUP_NAME,
        "count_rust_0_2_p_d_a1ec6d894e5854aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1ec6d894e5854aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1ec6d894e5854aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1ec6d894e5854aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1ec6d894e5854aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1ec6d894e5854aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1ec6d894e5854aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1ec6d894e5854aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1ec6d894e5854aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1ec6d894e5854aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1ec6d894e5854aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1ec6d894e5854aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1ec6d894e5854aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1ec6d894e5854aa)]
    fn reference_a1ec6d894e5854aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1ec6d894e5854aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3500840e57bea598(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3500840E57BEA598,
        GROUP_NAME,
        "count_pcre_0_2_jc_build_3500840e57bea598"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3500840e57bea598)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3500840e57bea598)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3500840e57bea598)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3500840e57bea598)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3500840e57bea598)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3500840e57bea598)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3500840e57bea598)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3500840e57bea598)]
    #[bench::space_run(args = (8usize), setup = setup_native_3500840e57bea598)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3500840e57bea598)]
    #[bench::alternating(args = (10usize), setup = setup_native_3500840e57bea598)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3500840e57bea598)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3500840e57bea598)]
    fn native_3500840e57bea598(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3500840e57bea598"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3500840e57bea598(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3500840E57BEA598,
        GROUP_NAME,
        "count_rust_0_2_jc_build_3500840e57bea598"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3500840e57bea598)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3500840e57bea598)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3500840e57bea598)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3500840e57bea598)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3500840e57bea598)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3500840e57bea598)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3500840e57bea598)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3500840e57bea598)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3500840e57bea598)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3500840e57bea598)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3500840e57bea598)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3500840e57bea598)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3500840e57bea598)]
    fn rust_3500840e57bea598(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3500840e57bea598"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3500840e57bea598(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3500840E57BEA598,
        GROUP_NAME,
        "count_rust_0_2_jc_build_3500840e57bea598"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3500840e57bea598)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3500840e57bea598)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3500840e57bea598)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3500840e57bea598)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3500840e57bea598)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3500840e57bea598)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3500840e57bea598)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3500840e57bea598)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3500840e57bea598)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3500840e57bea598)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3500840e57bea598)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3500840e57bea598)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3500840e57bea598)]
    fn reference_3500840e57bea598(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3500840e57bea598"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc5132d8a359bf3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC5132D8A359BF3B,
        GROUP_NAME,
        "count_pcre_0_2_mytab_build_bc5132d8a359bf3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc5132d8a359bf3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc5132d8a359bf3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc5132d8a359bf3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc5132d8a359bf3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc5132d8a359bf3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc5132d8a359bf3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc5132d8a359bf3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc5132d8a359bf3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc5132d8a359bf3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc5132d8a359bf3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc5132d8a359bf3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc5132d8a359bf3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc5132d8a359bf3b)]
    fn native_bc5132d8a359bf3b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc5132d8a359bf3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc5132d8a359bf3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC5132D8A359BF3B,
        GROUP_NAME,
        "count_rust_0_2_mytab_build_bc5132d8a359bf3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc5132d8a359bf3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc5132d8a359bf3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc5132d8a359bf3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc5132d8a359bf3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc5132d8a359bf3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc5132d8a359bf3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc5132d8a359bf3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc5132d8a359bf3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc5132d8a359bf3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc5132d8a359bf3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc5132d8a359bf3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc5132d8a359bf3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc5132d8a359bf3b)]
    fn rust_bc5132d8a359bf3b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc5132d8a359bf3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc5132d8a359bf3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC5132D8A359BF3B,
        GROUP_NAME,
        "count_rust_0_2_mytab_build_bc5132d8a359bf3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc5132d8a359bf3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc5132d8a359bf3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc5132d8a359bf3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc5132d8a359bf3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc5132d8a359bf3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc5132d8a359bf3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc5132d8a359bf3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc5132d8a359bf3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc5132d8a359bf3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc5132d8a359bf3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc5132d8a359bf3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc5132d8a359bf3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc5132d8a359bf3b)]
    fn reference_bc5132d8a359bf3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc5132d8a359bf3b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d77d14eff1f91486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D77D14EFF1F91486,
        GROUP_NAME,
        "count_pcre_0_2_ibak_build_d77d14eff1f91486"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d77d14eff1f91486)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d77d14eff1f91486)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d77d14eff1f91486)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d77d14eff1f91486)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d77d14eff1f91486)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d77d14eff1f91486)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d77d14eff1f91486)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d77d14eff1f91486)]
    #[bench::space_run(args = (8usize), setup = setup_native_d77d14eff1f91486)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d77d14eff1f91486)]
    #[bench::alternating(args = (10usize), setup = setup_native_d77d14eff1f91486)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d77d14eff1f91486)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d77d14eff1f91486)]
    fn native_d77d14eff1f91486(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d77d14eff1f91486"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d77d14eff1f91486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D77D14EFF1F91486,
        GROUP_NAME,
        "count_rust_0_2_ibak_build_d77d14eff1f91486"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d77d14eff1f91486)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d77d14eff1f91486)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d77d14eff1f91486)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d77d14eff1f91486)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d77d14eff1f91486)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d77d14eff1f91486)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d77d14eff1f91486)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d77d14eff1f91486)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d77d14eff1f91486)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d77d14eff1f91486)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d77d14eff1f91486)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d77d14eff1f91486)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d77d14eff1f91486)]
    fn rust_d77d14eff1f91486(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d77d14eff1f91486"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d77d14eff1f91486(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D77D14EFF1F91486,
        GROUP_NAME,
        "count_rust_0_2_ibak_build_d77d14eff1f91486"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d77d14eff1f91486)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d77d14eff1f91486)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d77d14eff1f91486)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d77d14eff1f91486)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d77d14eff1f91486)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d77d14eff1f91486)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d77d14eff1f91486)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d77d14eff1f91486)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d77d14eff1f91486)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d77d14eff1f91486)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d77d14eff1f91486)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d77d14eff1f91486)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d77d14eff1f91486)]
    fn reference_d77d14eff1f91486(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d77d14eff1f91486"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93deb64b0653851a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93DEB64B0653851A,
        GROUP_NAME,
        "count_pcre_0_2_sk_0_93deb64b0653851a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93deb64b0653851a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93deb64b0653851a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93deb64b0653851a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93deb64b0653851a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93deb64b0653851a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93deb64b0653851a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93deb64b0653851a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93deb64b0653851a)]
    #[bench::space_run(args = (8usize), setup = setup_native_93deb64b0653851a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93deb64b0653851a)]
    #[bench::alternating(args = (10usize), setup = setup_native_93deb64b0653851a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93deb64b0653851a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93deb64b0653851a)]
    fn native_93deb64b0653851a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93deb64b0653851a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93deb64b0653851a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93DEB64B0653851A,
        GROUP_NAME,
        "count_rust_0_2_sk_0_93deb64b0653851a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93deb64b0653851a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93deb64b0653851a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93deb64b0653851a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93deb64b0653851a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93deb64b0653851a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93deb64b0653851a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93deb64b0653851a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93deb64b0653851a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93deb64b0653851a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93deb64b0653851a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93deb64b0653851a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93deb64b0653851a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93deb64b0653851a)]
    fn rust_93deb64b0653851a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93deb64b0653851a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93deb64b0653851a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93DEB64B0653851A,
        GROUP_NAME,
        "count_rust_0_2_sk_0_93deb64b0653851a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93deb64b0653851a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93deb64b0653851a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93deb64b0653851a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93deb64b0653851a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93deb64b0653851a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93deb64b0653851a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93deb64b0653851a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93deb64b0653851a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93deb64b0653851a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93deb64b0653851a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93deb64b0653851a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93deb64b0653851a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93deb64b0653851a)]
    fn reference_93deb64b0653851a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93deb64b0653851a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ecc5f7d0a4031b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9ECC5F7D0A4031B6,
        GROUP_NAME,
        "count_pcre_0_2_gtablet_0_9ecc5f7d0a4031b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ecc5f7d0a4031b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ecc5f7d0a4031b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ecc5f7d0a4031b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ecc5f7d0a4031b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ecc5f7d0a4031b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ecc5f7d0a4031b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ecc5f7d0a4031b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ecc5f7d0a4031b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ecc5f7d0a4031b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ecc5f7d0a4031b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ecc5f7d0a4031b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ecc5f7d0a4031b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ecc5f7d0a4031b6)]
    fn native_9ecc5f7d0a4031b6(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ecc5f7d0a4031b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ecc5f7d0a4031b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9ECC5F7D0A4031B6,
        GROUP_NAME,
        "count_rust_0_2_gtablet_0_9ecc5f7d0a4031b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ecc5f7d0a4031b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ecc5f7d0a4031b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ecc5f7d0a4031b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ecc5f7d0a4031b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ecc5f7d0a4031b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ecc5f7d0a4031b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ecc5f7d0a4031b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ecc5f7d0a4031b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ecc5f7d0a4031b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ecc5f7d0a4031b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ecc5f7d0a4031b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ecc5f7d0a4031b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ecc5f7d0a4031b6)]
    fn rust_9ecc5f7d0a4031b6(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ecc5f7d0a4031b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ecc5f7d0a4031b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9ECC5F7D0A4031B6,
        GROUP_NAME,
        "count_rust_0_2_gtablet_0_9ecc5f7d0a4031b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ecc5f7d0a4031b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ecc5f7d0a4031b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ecc5f7d0a4031b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ecc5f7d0a4031b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ecc5f7d0a4031b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ecc5f7d0a4031b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ecc5f7d0a4031b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ecc5f7d0a4031b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ecc5f7d0a4031b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ecc5f7d0a4031b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ecc5f7d0a4031b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ecc5f7d0a4031b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ecc5f7d0a4031b6)]
    fn reference_9ecc5f7d0a4031b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ecc5f7d0a4031b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac89535abaee318b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC89535ABAEE318B,
        GROUP_NAME,
        "count_pcre_0_2_iq_0_ac89535abaee318b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac89535abaee318b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac89535abaee318b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac89535abaee318b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac89535abaee318b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac89535abaee318b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac89535abaee318b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac89535abaee318b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac89535abaee318b)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac89535abaee318b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac89535abaee318b)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac89535abaee318b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac89535abaee318b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac89535abaee318b)]
    fn native_ac89535abaee318b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac89535abaee318b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac89535abaee318b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC89535ABAEE318B,
        GROUP_NAME,
        "count_rust_0_2_iq_0_ac89535abaee318b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac89535abaee318b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac89535abaee318b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac89535abaee318b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac89535abaee318b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac89535abaee318b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac89535abaee318b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac89535abaee318b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac89535abaee318b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac89535abaee318b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac89535abaee318b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac89535abaee318b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac89535abaee318b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac89535abaee318b)]
    fn rust_ac89535abaee318b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac89535abaee318b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac89535abaee318b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC89535ABAEE318B,
        GROUP_NAME,
        "count_rust_0_2_iq_0_ac89535abaee318b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac89535abaee318b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac89535abaee318b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac89535abaee318b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac89535abaee318b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac89535abaee318b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac89535abaee318b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac89535abaee318b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac89535abaee318b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac89535abaee318b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac89535abaee318b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac89535abaee318b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac89535abaee318b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac89535abaee318b)]
    fn reference_ac89535abaee318b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac89535abaee318b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb33b662fe96f8a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB33B662FE96F8A4,
        GROUP_NAME,
        "count_pcre_0_2_g_f_bb33b662fe96f8a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb33b662fe96f8a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb33b662fe96f8a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb33b662fe96f8a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb33b662fe96f8a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb33b662fe96f8a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb33b662fe96f8a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb33b662fe96f8a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb33b662fe96f8a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb33b662fe96f8a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb33b662fe96f8a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb33b662fe96f8a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb33b662fe96f8a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb33b662fe96f8a4)]
    fn native_bb33b662fe96f8a4(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb33b662fe96f8a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb33b662fe96f8a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB33B662FE96F8A4,
        GROUP_NAME,
        "count_rust_0_2_g_f_bb33b662fe96f8a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb33b662fe96f8a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb33b662fe96f8a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb33b662fe96f8a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb33b662fe96f8a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb33b662fe96f8a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb33b662fe96f8a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb33b662fe96f8a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb33b662fe96f8a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb33b662fe96f8a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb33b662fe96f8a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb33b662fe96f8a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb33b662fe96f8a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb33b662fe96f8a4)]
    fn rust_bb33b662fe96f8a4(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb33b662fe96f8a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb33b662fe96f8a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB33B662FE96F8A4,
        GROUP_NAME,
        "count_rust_0_2_g_f_bb33b662fe96f8a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb33b662fe96f8a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb33b662fe96f8a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb33b662fe96f8a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb33b662fe96f8a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb33b662fe96f8a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb33b662fe96f8a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb33b662fe96f8a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb33b662fe96f8a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb33b662fe96f8a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb33b662fe96f8a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb33b662fe96f8a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb33b662fe96f8a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb33b662fe96f8a4)]
    fn reference_bb33b662fe96f8a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb33b662fe96f8a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6a4fa7be60f5e8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6A4FA7BE60F5E8A,
        GROUP_NAME,
        "count_pcre_0_2_tagi_mid_e6a4fa7be60f5e8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6a4fa7be60f5e8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6a4fa7be60f5e8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6a4fa7be60f5e8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6a4fa7be60f5e8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6a4fa7be60f5e8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6a4fa7be60f5e8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6a4fa7be60f5e8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6a4fa7be60f5e8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6a4fa7be60f5e8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6a4fa7be60f5e8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6a4fa7be60f5e8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6a4fa7be60f5e8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6a4fa7be60f5e8a)]
    fn native_e6a4fa7be60f5e8a(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6a4fa7be60f5e8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6a4fa7be60f5e8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6A4FA7BE60F5E8A,
        GROUP_NAME,
        "count_rust_0_2_tagi_mid_e6a4fa7be60f5e8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6a4fa7be60f5e8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6a4fa7be60f5e8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6a4fa7be60f5e8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6a4fa7be60f5e8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6a4fa7be60f5e8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6a4fa7be60f5e8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6a4fa7be60f5e8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6a4fa7be60f5e8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6a4fa7be60f5e8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6a4fa7be60f5e8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6a4fa7be60f5e8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6a4fa7be60f5e8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6a4fa7be60f5e8a)]
    fn rust_e6a4fa7be60f5e8a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6a4fa7be60f5e8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6a4fa7be60f5e8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6A4FA7BE60F5E8A,
        GROUP_NAME,
        "count_rust_0_2_tagi_mid_e6a4fa7be60f5e8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6a4fa7be60f5e8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6a4fa7be60f5e8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6a4fa7be60f5e8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6a4fa7be60f5e8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6a4fa7be60f5e8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6a4fa7be60f5e8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6a4fa7be60f5e8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6a4fa7be60f5e8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6a4fa7be60f5e8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6a4fa7be60f5e8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6a4fa7be60f5e8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6a4fa7be60f5e8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6a4fa7be60f5e8a)]
    fn reference_e6a4fa7be60f5e8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6a4fa7be60f5e8a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c8f3b83abf02835(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C8F3B83ABF02835,
        GROUP_NAME,
        "count_pcre_0_2_q_mm_3c8f3b83abf02835"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c8f3b83abf02835)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c8f3b83abf02835)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c8f3b83abf02835)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c8f3b83abf02835)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c8f3b83abf02835)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c8f3b83abf02835)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c8f3b83abf02835)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c8f3b83abf02835)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c8f3b83abf02835)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c8f3b83abf02835)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c8f3b83abf02835)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c8f3b83abf02835)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c8f3b83abf02835)]
    fn native_3c8f3b83abf02835(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c8f3b83abf02835"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c8f3b83abf02835(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C8F3B83ABF02835,
        GROUP_NAME,
        "count_rust_0_2_q_mm_3c8f3b83abf02835"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c8f3b83abf02835)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c8f3b83abf02835)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c8f3b83abf02835)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c8f3b83abf02835)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c8f3b83abf02835)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c8f3b83abf02835)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c8f3b83abf02835)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c8f3b83abf02835)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c8f3b83abf02835)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c8f3b83abf02835)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c8f3b83abf02835)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c8f3b83abf02835)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c8f3b83abf02835)]
    fn rust_3c8f3b83abf02835(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c8f3b83abf02835"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c8f3b83abf02835(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C8F3B83ABF02835,
        GROUP_NAME,
        "count_rust_0_2_q_mm_3c8f3b83abf02835"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c8f3b83abf02835)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c8f3b83abf02835)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c8f3b83abf02835)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c8f3b83abf02835)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c8f3b83abf02835)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c8f3b83abf02835)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c8f3b83abf02835)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c8f3b83abf02835)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c8f3b83abf02835)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c8f3b83abf02835)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c8f3b83abf02835)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c8f3b83abf02835)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c8f3b83abf02835)]
    fn reference_3c8f3b83abf02835(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c8f3b83abf02835"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9223fd156a3e4f0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9223FD156A3E4F0E,
        GROUP_NAME,
        "count_pcre_0_2_q_mm_9223fd156a3e4f0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9223fd156a3e4f0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9223fd156a3e4f0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9223fd156a3e4f0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9223fd156a3e4f0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9223fd156a3e4f0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9223fd156a3e4f0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9223fd156a3e4f0e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9223fd156a3e4f0e)]
    #[bench::space_run(args = (8usize), setup = setup_native_9223fd156a3e4f0e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9223fd156a3e4f0e)]
    #[bench::alternating(args = (10usize), setup = setup_native_9223fd156a3e4f0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9223fd156a3e4f0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9223fd156a3e4f0e)]
    fn native_9223fd156a3e4f0e(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9223fd156a3e4f0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9223fd156a3e4f0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9223FD156A3E4F0E,
        GROUP_NAME,
        "count_rust_0_2_q_mm_9223fd156a3e4f0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9223fd156a3e4f0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9223fd156a3e4f0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9223fd156a3e4f0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9223fd156a3e4f0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9223fd156a3e4f0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9223fd156a3e4f0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9223fd156a3e4f0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9223fd156a3e4f0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9223fd156a3e4f0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9223fd156a3e4f0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9223fd156a3e4f0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9223fd156a3e4f0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9223fd156a3e4f0e)]
    fn rust_9223fd156a3e4f0e(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9223fd156a3e4f0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9223fd156a3e4f0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9223FD156A3E4F0E,
        GROUP_NAME,
        "count_rust_0_2_q_mm_9223fd156a3e4f0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9223fd156a3e4f0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9223fd156a3e4f0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9223fd156a3e4f0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9223fd156a3e4f0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9223fd156a3e4f0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9223fd156a3e4f0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9223fd156a3e4f0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9223fd156a3e4f0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9223fd156a3e4f0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9223fd156a3e4f0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9223fd156a3e4f0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9223fd156a3e4f0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9223fd156a3e4f0e)]
    fn reference_9223fd156a3e4f0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9223fd156a3e4f0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d425466fb67db7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D425466FB67DB7D,
        GROUP_NAME,
        "count_pcre_0_2_mid_d_3d425466fb67db7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d425466fb67db7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d425466fb67db7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d425466fb67db7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d425466fb67db7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d425466fb67db7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d425466fb67db7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d425466fb67db7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d425466fb67db7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d425466fb67db7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d425466fb67db7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d425466fb67db7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d425466fb67db7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d425466fb67db7d)]
    fn native_3d425466fb67db7d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d425466fb67db7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d425466fb67db7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D425466FB67DB7D,
        GROUP_NAME,
        "count_rust_0_2_mid_d_3d425466fb67db7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d425466fb67db7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d425466fb67db7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d425466fb67db7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d425466fb67db7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d425466fb67db7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d425466fb67db7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d425466fb67db7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d425466fb67db7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d425466fb67db7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d425466fb67db7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d425466fb67db7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d425466fb67db7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d425466fb67db7d)]
    fn rust_3d425466fb67db7d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d425466fb67db7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d425466fb67db7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D425466FB67DB7D,
        GROUP_NAME,
        "count_rust_0_2_mid_d_3d425466fb67db7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d425466fb67db7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d425466fb67db7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d425466fb67db7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d425466fb67db7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d425466fb67db7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d425466fb67db7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d425466fb67db7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d425466fb67db7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d425466fb67db7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d425466fb67db7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d425466fb67db7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d425466fb67db7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d425466fb67db7d)]
    fn reference_3d425466fb67db7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d425466fb67db7d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bcd2010e23bc04ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BCD2010E23BC04CE,
        GROUP_NAME,
        "count_pcre_0_2_nabi2_1_bcd2010e23bc04ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bcd2010e23bc04ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bcd2010e23bc04ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bcd2010e23bc04ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bcd2010e23bc04ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bcd2010e23bc04ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bcd2010e23bc04ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bcd2010e23bc04ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bcd2010e23bc04ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_bcd2010e23bc04ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bcd2010e23bc04ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_bcd2010e23bc04ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bcd2010e23bc04ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bcd2010e23bc04ce)]
    fn native_bcd2010e23bc04ce(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bcd2010e23bc04ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcd2010e23bc04ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCD2010E23BC04CE,
        GROUP_NAME,
        "count_rust_0_2_nabi2_1_bcd2010e23bc04ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcd2010e23bc04ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcd2010e23bc04ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcd2010e23bc04ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcd2010e23bc04ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcd2010e23bc04ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcd2010e23bc04ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcd2010e23bc04ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcd2010e23bc04ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcd2010e23bc04ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcd2010e23bc04ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcd2010e23bc04ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcd2010e23bc04ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcd2010e23bc04ce)]
    fn rust_bcd2010e23bc04ce(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcd2010e23bc04ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcd2010e23bc04ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCD2010E23BC04CE,
        GROUP_NAME,
        "count_rust_0_2_nabi2_1_bcd2010e23bc04ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcd2010e23bc04ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcd2010e23bc04ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcd2010e23bc04ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcd2010e23bc04ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcd2010e23bc04ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcd2010e23bc04ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcd2010e23bc04ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcd2010e23bc04ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcd2010e23bc04ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcd2010e23bc04ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcd2010e23bc04ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcd2010e23bc04ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcd2010e23bc04ce)]
    fn reference_bcd2010e23bc04ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcd2010e23bc04ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_150e9d7b9bd7c6ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_150E9D7B9BD7C6EF,
        GROUP_NAME,
        "count_pcre_0_2_sp_t_150e9d7b9bd7c6ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_150e9d7b9bd7c6ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_150e9d7b9bd7c6ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_150e9d7b9bd7c6ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_150e9d7b9bd7c6ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_150e9d7b9bd7c6ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_150e9d7b9bd7c6ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_150e9d7b9bd7c6ef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_150e9d7b9bd7c6ef)]
    #[bench::space_run(args = (8usize), setup = setup_native_150e9d7b9bd7c6ef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_150e9d7b9bd7c6ef)]
    #[bench::alternating(args = (10usize), setup = setup_native_150e9d7b9bd7c6ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_150e9d7b9bd7c6ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_150e9d7b9bd7c6ef)]
    fn native_150e9d7b9bd7c6ef(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_150e9d7b9bd7c6ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_150e9d7b9bd7c6ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_150E9D7B9BD7C6EF,
        GROUP_NAME,
        "count_rust_0_2_sp_t_150e9d7b9bd7c6ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_150e9d7b9bd7c6ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_150e9d7b9bd7c6ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_150e9d7b9bd7c6ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_150e9d7b9bd7c6ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_150e9d7b9bd7c6ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_150e9d7b9bd7c6ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_150e9d7b9bd7c6ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_150e9d7b9bd7c6ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_150e9d7b9bd7c6ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_150e9d7b9bd7c6ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_150e9d7b9bd7c6ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_150e9d7b9bd7c6ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_150e9d7b9bd7c6ef)]
    fn rust_150e9d7b9bd7c6ef(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_150e9d7b9bd7c6ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_150e9d7b9bd7c6ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_150E9D7B9BD7C6EF,
        GROUP_NAME,
        "count_rust_0_2_sp_t_150e9d7b9bd7c6ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_150e9d7b9bd7c6ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_150e9d7b9bd7c6ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_150e9d7b9bd7c6ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_150e9d7b9bd7c6ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_150e9d7b9bd7c6ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_150e9d7b9bd7c6ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_150e9d7b9bd7c6ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_150e9d7b9bd7c6ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_150e9d7b9bd7c6ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_150e9d7b9bd7c6ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_150e9d7b9bd7c6ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_150e9d7b9bd7c6ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_150e9d7b9bd7c6ef)]
    fn reference_150e9d7b9bd7c6ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_150e9d7b9bd7c6ef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05fd8a47e8daa63a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05FD8A47E8DAA63A,
        GROUP_NAME,
        "count_pcre_0_2_touch_d_05fd8a47e8daa63a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05fd8a47e8daa63a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05fd8a47e8daa63a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05fd8a47e8daa63a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05fd8a47e8daa63a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05fd8a47e8daa63a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05fd8a47e8daa63a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05fd8a47e8daa63a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05fd8a47e8daa63a)]
    #[bench::space_run(args = (8usize), setup = setup_native_05fd8a47e8daa63a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05fd8a47e8daa63a)]
    #[bench::alternating(args = (10usize), setup = setup_native_05fd8a47e8daa63a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05fd8a47e8daa63a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05fd8a47e8daa63a)]
    fn native_05fd8a47e8daa63a(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05fd8a47e8daa63a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05fd8a47e8daa63a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05FD8A47E8DAA63A,
        GROUP_NAME,
        "count_rust_0_2_touch_d_05fd8a47e8daa63a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05fd8a47e8daa63a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05fd8a47e8daa63a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05fd8a47e8daa63a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05fd8a47e8daa63a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05fd8a47e8daa63a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05fd8a47e8daa63a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05fd8a47e8daa63a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05fd8a47e8daa63a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05fd8a47e8daa63a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05fd8a47e8daa63a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05fd8a47e8daa63a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05fd8a47e8daa63a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05fd8a47e8daa63a)]
    fn rust_05fd8a47e8daa63a(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05fd8a47e8daa63a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05fd8a47e8daa63a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05FD8A47E8DAA63A,
        GROUP_NAME,
        "count_rust_0_2_touch_d_05fd8a47e8daa63a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05fd8a47e8daa63a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05fd8a47e8daa63a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05fd8a47e8daa63a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05fd8a47e8daa63a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05fd8a47e8daa63a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05fd8a47e8daa63a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05fd8a47e8daa63a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05fd8a47e8daa63a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05fd8a47e8daa63a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05fd8a47e8daa63a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05fd8a47e8daa63a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05fd8a47e8daa63a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05fd8a47e8daa63a)]
    fn reference_05fd8a47e8daa63a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05fd8a47e8daa63a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62381740a4448210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62381740A4448210,
        GROUP_NAME,
        "count_pcre_0_2_n_d_62381740a4448210"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62381740a4448210)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62381740a4448210)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62381740a4448210)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62381740a4448210)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62381740a4448210)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62381740a4448210)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62381740a4448210)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62381740a4448210)]
    #[bench::space_run(args = (8usize), setup = setup_native_62381740a4448210)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62381740a4448210)]
    #[bench::alternating(args = (10usize), setup = setup_native_62381740a4448210)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62381740a4448210)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62381740a4448210)]
    fn native_62381740a4448210(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62381740a4448210"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62381740a4448210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62381740A4448210,
        GROUP_NAME,
        "count_rust_0_2_n_d_62381740a4448210"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62381740a4448210)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62381740a4448210)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62381740a4448210)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62381740a4448210)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62381740a4448210)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62381740a4448210)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62381740a4448210)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62381740a4448210)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62381740a4448210)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62381740a4448210)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62381740a4448210)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62381740a4448210)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62381740a4448210)]
    fn rust_62381740a4448210(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62381740a4448210"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62381740a4448210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62381740A4448210,
        GROUP_NAME,
        "count_rust_0_2_n_d_62381740a4448210"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62381740a4448210)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62381740a4448210)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62381740a4448210)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62381740a4448210)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62381740a4448210)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62381740a4448210)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62381740a4448210)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62381740a4448210)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62381740a4448210)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62381740a4448210)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62381740a4448210)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62381740a4448210)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62381740a4448210)]
    fn reference_62381740a4448210(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62381740a4448210"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fcf01e772700ac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FCF01E772700AC6,
        GROUP_NAME,
        "count_pcre_0_2_p_d_8fcf01e772700ac6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fcf01e772700ac6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fcf01e772700ac6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fcf01e772700ac6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fcf01e772700ac6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fcf01e772700ac6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fcf01e772700ac6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fcf01e772700ac6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fcf01e772700ac6)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fcf01e772700ac6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fcf01e772700ac6)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fcf01e772700ac6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fcf01e772700ac6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fcf01e772700ac6)]
    fn native_8fcf01e772700ac6(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fcf01e772700ac6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fcf01e772700ac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FCF01E772700AC6,
        GROUP_NAME,
        "count_rust_0_2_p_d_8fcf01e772700ac6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fcf01e772700ac6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fcf01e772700ac6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fcf01e772700ac6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fcf01e772700ac6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fcf01e772700ac6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fcf01e772700ac6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fcf01e772700ac6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fcf01e772700ac6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fcf01e772700ac6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fcf01e772700ac6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fcf01e772700ac6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fcf01e772700ac6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fcf01e772700ac6)]
    fn rust_8fcf01e772700ac6(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fcf01e772700ac6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fcf01e772700ac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FCF01E772700AC6,
        GROUP_NAME,
        "count_rust_0_2_p_d_8fcf01e772700ac6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fcf01e772700ac6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fcf01e772700ac6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fcf01e772700ac6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fcf01e772700ac6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fcf01e772700ac6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fcf01e772700ac6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fcf01e772700ac6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fcf01e772700ac6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fcf01e772700ac6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fcf01e772700ac6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fcf01e772700ac6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fcf01e772700ac6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fcf01e772700ac6)]
    fn reference_8fcf01e772700ac6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fcf01e772700ac6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96b70edb875a38b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96B70EDB875A38B2,
        GROUP_NAME,
        "count_pcre_0_2_l_d_96b70edb875a38b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96b70edb875a38b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96b70edb875a38b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96b70edb875a38b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96b70edb875a38b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96b70edb875a38b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96b70edb875a38b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96b70edb875a38b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96b70edb875a38b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_96b70edb875a38b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96b70edb875a38b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_96b70edb875a38b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96b70edb875a38b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96b70edb875a38b2)]
    fn native_96b70edb875a38b2(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96b70edb875a38b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96b70edb875a38b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96B70EDB875A38B2,
        GROUP_NAME,
        "count_rust_0_2_l_d_96b70edb875a38b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96b70edb875a38b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96b70edb875a38b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96b70edb875a38b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96b70edb875a38b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96b70edb875a38b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96b70edb875a38b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96b70edb875a38b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96b70edb875a38b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96b70edb875a38b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96b70edb875a38b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96b70edb875a38b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96b70edb875a38b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96b70edb875a38b2)]
    fn rust_96b70edb875a38b2(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96b70edb875a38b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96b70edb875a38b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96B70EDB875A38B2,
        GROUP_NAME,
        "count_rust_0_2_l_d_96b70edb875a38b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96b70edb875a38b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96b70edb875a38b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96b70edb875a38b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96b70edb875a38b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96b70edb875a38b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96b70edb875a38b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96b70edb875a38b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96b70edb875a38b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96b70edb875a38b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96b70edb875a38b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96b70edb875a38b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96b70edb875a38b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96b70edb875a38b2)]
    fn reference_96b70edb875a38b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96b70edb875a38b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d792584d50505b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D792584D50505B8,
        GROUP_NAME,
        "count_pcre_0_2_so_d_9d792584d50505b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d792584d50505b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d792584d50505b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d792584d50505b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d792584d50505b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d792584d50505b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d792584d50505b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d792584d50505b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d792584d50505b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d792584d50505b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d792584d50505b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d792584d50505b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d792584d50505b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d792584d50505b8)]
    fn native_9d792584d50505b8(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d792584d50505b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d792584d50505b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D792584D50505B8,
        GROUP_NAME,
        "count_rust_0_2_so_d_9d792584d50505b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d792584d50505b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d792584d50505b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d792584d50505b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d792584d50505b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d792584d50505b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d792584d50505b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d792584d50505b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d792584d50505b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d792584d50505b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d792584d50505b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d792584d50505b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d792584d50505b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d792584d50505b8)]
    fn rust_9d792584d50505b8(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d792584d50505b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d792584d50505b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D792584D50505B8,
        GROUP_NAME,
        "count_rust_0_2_so_d_9d792584d50505b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d792584d50505b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d792584d50505b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d792584d50505b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d792584d50505b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d792584d50505b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d792584d50505b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d792584d50505b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d792584d50505b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d792584d50505b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d792584d50505b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d792584d50505b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d792584d50505b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d792584d50505b8)]
    fn reference_9d792584d50505b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d792584d50505b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2852896340993be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2852896340993BE,
        GROUP_NAME,
        "count_pcre_0_2_ht_d_a2852896340993be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2852896340993be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2852896340993be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2852896340993be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2852896340993be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2852896340993be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2852896340993be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2852896340993be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2852896340993be)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2852896340993be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2852896340993be)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2852896340993be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2852896340993be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2852896340993be)]
    fn native_a2852896340993be(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2852896340993be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2852896340993be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2852896340993BE,
        GROUP_NAME,
        "count_rust_0_2_ht_d_a2852896340993be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2852896340993be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2852896340993be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2852896340993be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2852896340993be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2852896340993be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2852896340993be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2852896340993be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2852896340993be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2852896340993be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2852896340993be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2852896340993be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2852896340993be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2852896340993be)]
    fn rust_a2852896340993be(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2852896340993be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2852896340993be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2852896340993BE,
        GROUP_NAME,
        "count_rust_0_2_ht_d_a2852896340993be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2852896340993be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2852896340993be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2852896340993be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2852896340993be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2852896340993be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2852896340993be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2852896340993be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2852896340993be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2852896340993be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2852896340993be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2852896340993be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2852896340993be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2852896340993be)]
    fn reference_a2852896340993be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2852896340993be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b35f068d97bc90cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B35F068D97BC90CC,
        GROUP_NAME,
        "count_pcre_0_2_sc_d_b35f068d97bc90cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b35f068d97bc90cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b35f068d97bc90cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b35f068d97bc90cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b35f068d97bc90cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b35f068d97bc90cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b35f068d97bc90cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b35f068d97bc90cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b35f068d97bc90cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_b35f068d97bc90cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b35f068d97bc90cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_b35f068d97bc90cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b35f068d97bc90cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b35f068d97bc90cc)]
    fn native_b35f068d97bc90cc(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b35f068d97bc90cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b35f068d97bc90cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B35F068D97BC90CC,
        GROUP_NAME,
        "count_rust_0_2_sc_d_b35f068d97bc90cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b35f068d97bc90cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b35f068d97bc90cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b35f068d97bc90cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b35f068d97bc90cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b35f068d97bc90cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b35f068d97bc90cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b35f068d97bc90cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b35f068d97bc90cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b35f068d97bc90cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b35f068d97bc90cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b35f068d97bc90cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b35f068d97bc90cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b35f068d97bc90cc)]
    fn rust_b35f068d97bc90cc(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b35f068d97bc90cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b35f068d97bc90cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B35F068D97BC90CC,
        GROUP_NAME,
        "count_rust_0_2_sc_d_b35f068d97bc90cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b35f068d97bc90cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b35f068d97bc90cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b35f068d97bc90cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b35f068d97bc90cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b35f068d97bc90cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b35f068d97bc90cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b35f068d97bc90cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b35f068d97bc90cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b35f068d97bc90cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b35f068d97bc90cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b35f068d97bc90cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b35f068d97bc90cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b35f068d97bc90cc)]
    fn reference_b35f068d97bc90cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b35f068d97bc90cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8ab3b3d79eef513(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8AB3B3D79EEF513,
        GROUP_NAME,
        "count_pcre_0_2_sh_d_f8ab3b3d79eef513"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8ab3b3d79eef513)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8ab3b3d79eef513)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8ab3b3d79eef513)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8ab3b3d79eef513)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8ab3b3d79eef513)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8ab3b3d79eef513)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8ab3b3d79eef513)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8ab3b3d79eef513)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8ab3b3d79eef513)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8ab3b3d79eef513)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8ab3b3d79eef513)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8ab3b3d79eef513)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8ab3b3d79eef513)]
    fn native_f8ab3b3d79eef513(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8ab3b3d79eef513"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8ab3b3d79eef513(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8AB3B3D79EEF513,
        GROUP_NAME,
        "count_rust_0_2_sh_d_f8ab3b3d79eef513"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8ab3b3d79eef513)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8ab3b3d79eef513)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8ab3b3d79eef513)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8ab3b3d79eef513)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8ab3b3d79eef513)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8ab3b3d79eef513)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8ab3b3d79eef513)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8ab3b3d79eef513)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8ab3b3d79eef513)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8ab3b3d79eef513)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8ab3b3d79eef513)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8ab3b3d79eef513)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8ab3b3d79eef513)]
    fn rust_f8ab3b3d79eef513(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8ab3b3d79eef513"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8ab3b3d79eef513(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8AB3B3D79EEF513,
        GROUP_NAME,
        "count_rust_0_2_sh_d_f8ab3b3d79eef513"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8ab3b3d79eef513)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8ab3b3d79eef513)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8ab3b3d79eef513)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8ab3b3d79eef513)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8ab3b3d79eef513)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8ab3b3d79eef513)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8ab3b3d79eef513)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8ab3b3d79eef513)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8ab3b3d79eef513)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8ab3b3d79eef513)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8ab3b3d79eef513)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8ab3b3d79eef513)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8ab3b3d79eef513)]
    fn reference_f8ab3b3d79eef513(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8ab3b3d79eef513"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff310f10f4e9dc18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF310F10F4E9DC18,
        GROUP_NAME,
        "count_pcre_0_2_f_d_ff310f10f4e9dc18"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff310f10f4e9dc18)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff310f10f4e9dc18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff310f10f4e9dc18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff310f10f4e9dc18)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff310f10f4e9dc18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff310f10f4e9dc18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff310f10f4e9dc18)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff310f10f4e9dc18)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff310f10f4e9dc18)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff310f10f4e9dc18)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff310f10f4e9dc18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff310f10f4e9dc18)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff310f10f4e9dc18)]
    fn native_ff310f10f4e9dc18(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff310f10f4e9dc18"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff310f10f4e9dc18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF310F10F4E9DC18,
        GROUP_NAME,
        "count_rust_0_2_f_d_ff310f10f4e9dc18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff310f10f4e9dc18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff310f10f4e9dc18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff310f10f4e9dc18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff310f10f4e9dc18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff310f10f4e9dc18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff310f10f4e9dc18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff310f10f4e9dc18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff310f10f4e9dc18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff310f10f4e9dc18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff310f10f4e9dc18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff310f10f4e9dc18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff310f10f4e9dc18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff310f10f4e9dc18)]
    fn rust_ff310f10f4e9dc18(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff310f10f4e9dc18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff310f10f4e9dc18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF310F10F4E9DC18,
        GROUP_NAME,
        "count_rust_0_2_f_d_ff310f10f4e9dc18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff310f10f4e9dc18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff310f10f4e9dc18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff310f10f4e9dc18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff310f10f4e9dc18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff310f10f4e9dc18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff310f10f4e9dc18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff310f10f4e9dc18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff310f10f4e9dc18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff310f10f4e9dc18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff310f10f4e9dc18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff310f10f4e9dc18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff310f10f4e9dc18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff310f10f4e9dc18)]
    fn reference_ff310f10f4e9dc18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff310f10f4e9dc18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6699936118ae365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6699936118AE365,
        GROUP_NAME,
        "count_pcre_0_2_q_d0_e6699936118ae365"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6699936118ae365)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6699936118ae365)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6699936118ae365)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6699936118ae365)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6699936118ae365)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6699936118ae365)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6699936118ae365)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6699936118ae365)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6699936118ae365)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6699936118ae365)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6699936118ae365)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6699936118ae365)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6699936118ae365)]
    fn native_e6699936118ae365(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6699936118ae365"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6699936118ae365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6699936118AE365,
        GROUP_NAME,
        "count_rust_0_2_q_d0_e6699936118ae365"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6699936118ae365)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6699936118ae365)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6699936118ae365)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6699936118ae365)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6699936118ae365)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6699936118ae365)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6699936118ae365)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6699936118ae365)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6699936118ae365)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6699936118ae365)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6699936118ae365)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6699936118ae365)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6699936118ae365)]
    fn rust_e6699936118ae365(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6699936118ae365"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6699936118ae365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6699936118AE365,
        GROUP_NAME,
        "count_rust_0_2_q_d0_e6699936118ae365"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6699936118ae365)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6699936118ae365)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6699936118ae365)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6699936118ae365)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6699936118ae365)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6699936118ae365)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6699936118ae365)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6699936118ae365)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6699936118ae365)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6699936118ae365)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6699936118ae365)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6699936118ae365)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6699936118ae365)]
    fn reference_e6699936118ae365(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6699936118ae365"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64eb36012a6378f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64EB36012A6378F0,
        GROUP_NAME,
        "count_pcre_0_2_mw_0_64eb36012a6378f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64eb36012a6378f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64eb36012a6378f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64eb36012a6378f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64eb36012a6378f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64eb36012a6378f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64eb36012a6378f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64eb36012a6378f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64eb36012a6378f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_64eb36012a6378f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64eb36012a6378f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_64eb36012a6378f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64eb36012a6378f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64eb36012a6378f0)]
    fn native_64eb36012a6378f0(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64eb36012a6378f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64eb36012a6378f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64EB36012A6378F0,
        GROUP_NAME,
        "count_rust_0_2_mw_0_64eb36012a6378f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64eb36012a6378f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64eb36012a6378f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64eb36012a6378f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64eb36012a6378f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64eb36012a6378f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64eb36012a6378f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64eb36012a6378f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64eb36012a6378f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64eb36012a6378f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64eb36012a6378f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64eb36012a6378f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64eb36012a6378f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64eb36012a6378f0)]
    fn rust_64eb36012a6378f0(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64eb36012a6378f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64eb36012a6378f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64EB36012A6378F0,
        GROUP_NAME,
        "count_rust_0_2_mw_0_64eb36012a6378f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64eb36012a6378f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64eb36012a6378f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64eb36012a6378f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64eb36012a6378f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64eb36012a6378f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64eb36012a6378f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64eb36012a6378f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64eb36012a6378f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64eb36012a6378f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64eb36012a6378f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64eb36012a6378f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64eb36012a6378f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64eb36012a6378f0)]
    fn reference_64eb36012a6378f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64eb36012a6378f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd4912221b5460cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD4912221B5460CF,
        GROUP_NAME,
        "count_pcre_0_2_t_07_cd4912221b5460cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd4912221b5460cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd4912221b5460cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd4912221b5460cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd4912221b5460cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd4912221b5460cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd4912221b5460cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd4912221b5460cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd4912221b5460cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd4912221b5460cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd4912221b5460cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd4912221b5460cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd4912221b5460cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd4912221b5460cf)]
    fn native_cd4912221b5460cf(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd4912221b5460cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd4912221b5460cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD4912221B5460CF,
        GROUP_NAME,
        "count_rust_0_2_t_07_cd4912221b5460cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd4912221b5460cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd4912221b5460cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd4912221b5460cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd4912221b5460cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd4912221b5460cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd4912221b5460cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd4912221b5460cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd4912221b5460cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd4912221b5460cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd4912221b5460cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd4912221b5460cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd4912221b5460cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd4912221b5460cf)]
    fn rust_cd4912221b5460cf(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd4912221b5460cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd4912221b5460cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD4912221B5460CF,
        GROUP_NAME,
        "count_rust_0_2_t_07_cd4912221b5460cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd4912221b5460cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd4912221b5460cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd4912221b5460cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd4912221b5460cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd4912221b5460cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd4912221b5460cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd4912221b5460cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd4912221b5460cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd4912221b5460cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd4912221b5460cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd4912221b5460cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd4912221b5460cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd4912221b5460cf)]
    fn reference_cd4912221b5460cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd4912221b5460cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e950c689bef004c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E950C689BEF004C0,
        GROUP_NAME,
        "count_pcre_0_2_idea_tab_e950c689bef004c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e950c689bef004c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e950c689bef004c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e950c689bef004c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e950c689bef004c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e950c689bef004c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e950c689bef004c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e950c689bef004c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e950c689bef004c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_e950c689bef004c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e950c689bef004c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_e950c689bef004c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e950c689bef004c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e950c689bef004c0)]
    fn native_e950c689bef004c0(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e950c689bef004c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e950c689bef004c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E950C689BEF004C0,
        GROUP_NAME,
        "count_rust_0_2_idea_tab_e950c689bef004c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e950c689bef004c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e950c689bef004c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e950c689bef004c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e950c689bef004c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e950c689bef004c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e950c689bef004c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e950c689bef004c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e950c689bef004c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e950c689bef004c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e950c689bef004c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e950c689bef004c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e950c689bef004c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e950c689bef004c0)]
    fn rust_e950c689bef004c0(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e950c689bef004c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e950c689bef004c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E950C689BEF004C0,
        GROUP_NAME,
        "count_rust_0_2_idea_tab_e950c689bef004c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e950c689bef004c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e950c689bef004c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e950c689bef004c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e950c689bef004c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e950c689bef004c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e950c689bef004c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e950c689bef004c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e950c689bef004c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e950c689bef004c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e950c689bef004c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e950c689bef004c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e950c689bef004c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e950c689bef004c0)]
    fn reference_e950c689bef004c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e950c689bef004c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da59746243714eaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA59746243714EAF,
        GROUP_NAME,
        "count_pcre_0_2_i_style_da59746243714eaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da59746243714eaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da59746243714eaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da59746243714eaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da59746243714eaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da59746243714eaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da59746243714eaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da59746243714eaf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da59746243714eaf)]
    #[bench::space_run(args = (8usize), setup = setup_native_da59746243714eaf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da59746243714eaf)]
    #[bench::alternating(args = (10usize), setup = setup_native_da59746243714eaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da59746243714eaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da59746243714eaf)]
    fn native_da59746243714eaf(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da59746243714eaf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da59746243714eaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA59746243714EAF,
        GROUP_NAME,
        "count_rust_0_2_i_style_da59746243714eaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da59746243714eaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da59746243714eaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da59746243714eaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da59746243714eaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da59746243714eaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da59746243714eaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da59746243714eaf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da59746243714eaf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da59746243714eaf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da59746243714eaf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da59746243714eaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da59746243714eaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da59746243714eaf)]
    fn rust_da59746243714eaf(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da59746243714eaf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da59746243714eaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA59746243714EAF,
        GROUP_NAME,
        "count_rust_0_2_i_style_da59746243714eaf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da59746243714eaf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da59746243714eaf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da59746243714eaf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da59746243714eaf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da59746243714eaf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da59746243714eaf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da59746243714eaf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da59746243714eaf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da59746243714eaf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da59746243714eaf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da59746243714eaf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da59746243714eaf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da59746243714eaf)]
    fn reference_da59746243714eaf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da59746243714eaf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_066779a200287d72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_066779A200287D72,
        GROUP_NAME,
        "count_rust_0_2_galaxy_ace_066779a200287d72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_066779a200287d72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_066779a200287d72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_066779a200287d72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_066779a200287d72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_066779a200287d72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_066779a200287d72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_066779a200287d72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_066779a200287d72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_066779a200287d72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_066779a200287d72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_066779a200287d72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_066779a200287d72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_066779a200287d72)]
    fn rust_066779a200287d72(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_066779a200287d72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_066779a200287d72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_066779A200287D72,
        GROUP_NAME,
        "count_rust_0_2_galaxy_ace_066779a200287d72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_066779a200287d72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_066779a200287d72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_066779a200287d72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_066779a200287d72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_066779a200287d72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_066779a200287d72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_066779a200287d72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_066779a200287d72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_066779a200287d72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_066779a200287d72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_066779a200287d72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_066779a200287d72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_066779a200287d72)]
    fn reference_066779a200287d72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_066779a200287d72"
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
                criterion::BenchmarkId::new(NATIVE_C7E478FDA0D953D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c7e478fda0d953d4(regime);
                    bencher.iter(|| native_c7e478fda0d953d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7E478FDA0D953D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7e478fda0d953d4(regime);
                    bencher.iter(|| rust_c7e478fda0d953d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7E478FDA0D953D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7e478fda0d953d4(regime);
                    bencher.iter(|| reference_c7e478fda0d953d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25852D9E29B5AA3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25852d9e29b5aa3c(regime);
                    bencher.iter(|| native_25852d9e29b5aa3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25852D9E29B5AA3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25852d9e29b5aa3c(regime);
                    bencher.iter(|| rust_25852d9e29b5aa3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25852D9E29B5AA3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25852d9e29b5aa3c(regime);
                    bencher.iter(|| reference_25852d9e29b5aa3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C00F9A0393950D50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c00f9a0393950d50(regime);
                    bencher.iter(|| native_c00f9a0393950d50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C00F9A0393950D50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c00f9a0393950d50(regime);
                    bencher.iter(|| rust_c00f9a0393950d50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C00F9A0393950D50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c00f9a0393950d50(regime);
                    bencher.iter(|| reference_c00f9a0393950d50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1EC6D894E5854AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1ec6d894e5854aa(regime);
                    bencher.iter(|| native_a1ec6d894e5854aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1EC6D894E5854AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1ec6d894e5854aa(regime);
                    bencher.iter(|| rust_a1ec6d894e5854aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1EC6D894E5854AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1ec6d894e5854aa(regime);
                    bencher.iter(|| reference_a1ec6d894e5854aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3500840E57BEA598.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3500840e57bea598(regime);
                    bencher.iter(|| native_3500840e57bea598(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3500840E57BEA598.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3500840e57bea598(regime);
                    bencher.iter(|| rust_3500840e57bea598(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3500840E57BEA598.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3500840e57bea598(regime);
                    bencher.iter(|| reference_3500840e57bea598(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC5132D8A359BF3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc5132d8a359bf3b(regime);
                    bencher.iter(|| native_bc5132d8a359bf3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC5132D8A359BF3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc5132d8a359bf3b(regime);
                    bencher.iter(|| rust_bc5132d8a359bf3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC5132D8A359BF3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc5132d8a359bf3b(regime);
                    bencher.iter(|| reference_bc5132d8a359bf3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D77D14EFF1F91486.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d77d14eff1f91486(regime);
                    bencher.iter(|| native_d77d14eff1f91486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D77D14EFF1F91486.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d77d14eff1f91486(regime);
                    bencher.iter(|| rust_d77d14eff1f91486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D77D14EFF1F91486.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d77d14eff1f91486(regime);
                    bencher.iter(|| reference_d77d14eff1f91486(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93DEB64B0653851A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93deb64b0653851a(regime);
                    bencher.iter(|| native_93deb64b0653851a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93DEB64B0653851A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93deb64b0653851a(regime);
                    bencher.iter(|| rust_93deb64b0653851a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93DEB64B0653851A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93deb64b0653851a(regime);
                    bencher.iter(|| reference_93deb64b0653851a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9ECC5F7D0A4031B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ecc5f7d0a4031b6(regime);
                    bencher.iter(|| native_9ecc5f7d0a4031b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9ECC5F7D0A4031B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ecc5f7d0a4031b6(regime);
                    bencher.iter(|| rust_9ecc5f7d0a4031b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9ECC5F7D0A4031B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ecc5f7d0a4031b6(regime);
                    bencher.iter(|| reference_9ecc5f7d0a4031b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC89535ABAEE318B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac89535abaee318b(regime);
                    bencher.iter(|| native_ac89535abaee318b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC89535ABAEE318B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac89535abaee318b(regime);
                    bencher.iter(|| rust_ac89535abaee318b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC89535ABAEE318B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac89535abaee318b(regime);
                    bencher.iter(|| reference_ac89535abaee318b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB33B662FE96F8A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb33b662fe96f8a4(regime);
                    bencher.iter(|| native_bb33b662fe96f8a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB33B662FE96F8A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb33b662fe96f8a4(regime);
                    bencher.iter(|| rust_bb33b662fe96f8a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB33B662FE96F8A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb33b662fe96f8a4(regime);
                    bencher.iter(|| reference_bb33b662fe96f8a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6A4FA7BE60F5E8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6a4fa7be60f5e8a(regime);
                    bencher.iter(|| native_e6a4fa7be60f5e8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6A4FA7BE60F5E8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6a4fa7be60f5e8a(regime);
                    bencher.iter(|| rust_e6a4fa7be60f5e8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6A4FA7BE60F5E8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6a4fa7be60f5e8a(regime);
                    bencher.iter(|| reference_e6a4fa7be60f5e8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C8F3B83ABF02835.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c8f3b83abf02835(regime);
                    bencher.iter(|| native_3c8f3b83abf02835(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C8F3B83ABF02835.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c8f3b83abf02835(regime);
                    bencher.iter(|| rust_3c8f3b83abf02835(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C8F3B83ABF02835.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c8f3b83abf02835(regime);
                    bencher.iter(|| reference_3c8f3b83abf02835(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9223FD156A3E4F0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9223fd156a3e4f0e(regime);
                    bencher.iter(|| native_9223fd156a3e4f0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9223FD156A3E4F0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9223fd156a3e4f0e(regime);
                    bencher.iter(|| rust_9223fd156a3e4f0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9223FD156A3E4F0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9223fd156a3e4f0e(regime);
                    bencher.iter(|| reference_9223fd156a3e4f0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D425466FB67DB7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d425466fb67db7d(regime);
                    bencher.iter(|| native_3d425466fb67db7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D425466FB67DB7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d425466fb67db7d(regime);
                    bencher.iter(|| rust_3d425466fb67db7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D425466FB67DB7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d425466fb67db7d(regime);
                    bencher.iter(|| reference_3d425466fb67db7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BCD2010E23BC04CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bcd2010e23bc04ce(regime);
                    bencher.iter(|| native_bcd2010e23bc04ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCD2010E23BC04CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcd2010e23bc04ce(regime);
                    bencher.iter(|| rust_bcd2010e23bc04ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCD2010E23BC04CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcd2010e23bc04ce(regime);
                    bencher.iter(|| reference_bcd2010e23bc04ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_150E9D7B9BD7C6EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_150e9d7b9bd7c6ef(regime);
                    bencher.iter(|| native_150e9d7b9bd7c6ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_150E9D7B9BD7C6EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_150e9d7b9bd7c6ef(regime);
                    bencher.iter(|| rust_150e9d7b9bd7c6ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_150E9D7B9BD7C6EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_150e9d7b9bd7c6ef(regime);
                    bencher.iter(|| reference_150e9d7b9bd7c6ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05FD8A47E8DAA63A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05fd8a47e8daa63a(regime);
                    bencher.iter(|| native_05fd8a47e8daa63a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05FD8A47E8DAA63A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05fd8a47e8daa63a(regime);
                    bencher.iter(|| rust_05fd8a47e8daa63a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05FD8A47E8DAA63A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05fd8a47e8daa63a(regime);
                    bencher.iter(|| reference_05fd8a47e8daa63a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62381740A4448210.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62381740a4448210(regime);
                    bencher.iter(|| native_62381740a4448210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62381740A4448210.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62381740a4448210(regime);
                    bencher.iter(|| rust_62381740a4448210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62381740A4448210.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62381740a4448210(regime);
                    bencher.iter(|| reference_62381740a4448210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FCF01E772700AC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fcf01e772700ac6(regime);
                    bencher.iter(|| native_8fcf01e772700ac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FCF01E772700AC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fcf01e772700ac6(regime);
                    bencher.iter(|| rust_8fcf01e772700ac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FCF01E772700AC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fcf01e772700ac6(regime);
                    bencher.iter(|| reference_8fcf01e772700ac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96B70EDB875A38B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96b70edb875a38b2(regime);
                    bencher.iter(|| native_96b70edb875a38b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96B70EDB875A38B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96b70edb875a38b2(regime);
                    bencher.iter(|| rust_96b70edb875a38b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96B70EDB875A38B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96b70edb875a38b2(regime);
                    bencher.iter(|| reference_96b70edb875a38b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D792584D50505B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d792584d50505b8(regime);
                    bencher.iter(|| native_9d792584d50505b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D792584D50505B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d792584d50505b8(regime);
                    bencher.iter(|| rust_9d792584d50505b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D792584D50505B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d792584d50505b8(regime);
                    bencher.iter(|| reference_9d792584d50505b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2852896340993BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2852896340993be(regime);
                    bencher.iter(|| native_a2852896340993be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2852896340993BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2852896340993be(regime);
                    bencher.iter(|| rust_a2852896340993be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2852896340993BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2852896340993be(regime);
                    bencher.iter(|| reference_a2852896340993be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B35F068D97BC90CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b35f068d97bc90cc(regime);
                    bencher.iter(|| native_b35f068d97bc90cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B35F068D97BC90CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b35f068d97bc90cc(regime);
                    bencher.iter(|| rust_b35f068d97bc90cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B35F068D97BC90CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b35f068d97bc90cc(regime);
                    bencher.iter(|| reference_b35f068d97bc90cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8AB3B3D79EEF513.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8ab3b3d79eef513(regime);
                    bencher.iter(|| native_f8ab3b3d79eef513(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8AB3B3D79EEF513.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8ab3b3d79eef513(regime);
                    bencher.iter(|| rust_f8ab3b3d79eef513(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8AB3B3D79EEF513.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8ab3b3d79eef513(regime);
                    bencher.iter(|| reference_f8ab3b3d79eef513(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF310F10F4E9DC18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff310f10f4e9dc18(regime);
                    bencher.iter(|| native_ff310f10f4e9dc18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF310F10F4E9DC18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff310f10f4e9dc18(regime);
                    bencher.iter(|| rust_ff310f10f4e9dc18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF310F10F4E9DC18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff310f10f4e9dc18(regime);
                    bencher.iter(|| reference_ff310f10f4e9dc18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6699936118AE365.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6699936118ae365(regime);
                    bencher.iter(|| native_e6699936118ae365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6699936118AE365.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6699936118ae365(regime);
                    bencher.iter(|| rust_e6699936118ae365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6699936118AE365.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6699936118ae365(regime);
                    bencher.iter(|| reference_e6699936118ae365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64EB36012A6378F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64eb36012a6378f0(regime);
                    bencher.iter(|| native_64eb36012a6378f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64EB36012A6378F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64eb36012a6378f0(regime);
                    bencher.iter(|| rust_64eb36012a6378f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64EB36012A6378F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64eb36012a6378f0(regime);
                    bencher.iter(|| reference_64eb36012a6378f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD4912221B5460CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd4912221b5460cf(regime);
                    bencher.iter(|| native_cd4912221b5460cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD4912221B5460CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd4912221b5460cf(regime);
                    bencher.iter(|| rust_cd4912221b5460cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD4912221B5460CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd4912221b5460cf(regime);
                    bencher.iter(|| reference_cd4912221b5460cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E950C689BEF004C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e950c689bef004c0(regime);
                    bencher.iter(|| native_e950c689bef004c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E950C689BEF004C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e950c689bef004c0(regime);
                    bencher.iter(|| rust_e950c689bef004c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E950C689BEF004C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e950c689bef004c0(regime);
                    bencher.iter(|| reference_e950c689bef004c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA59746243714EAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da59746243714eaf(regime);
                    bencher.iter(|| native_da59746243714eaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA59746243714EAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da59746243714eaf(regime);
                    bencher.iter(|| rust_da59746243714eaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA59746243714EAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da59746243714eaf(regime);
                    bencher.iter(|| reference_da59746243714eaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_066779A200287D72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_066779a200287d72(regime);
                    bencher.iter(|| rust_066779a200287d72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_066779A200287D72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_066779a200287d72(regime);
                    bencher.iter(|| reference_066779a200287d72(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C7E478FDA0D953D4 , RUST_C7E478FDA0D953D4 , REFERENCE_C7E478FDA0D953D4 , NATIVE_25852D9E29B5AA3C , RUST_25852D9E29B5AA3C , REFERENCE_25852D9E29B5AA3C , NATIVE_C00F9A0393950D50 , RUST_C00F9A0393950D50 , REFERENCE_C00F9A0393950D50 , NATIVE_A1EC6D894E5854AA , RUST_A1EC6D894E5854AA , REFERENCE_A1EC6D894E5854AA , NATIVE_3500840E57BEA598 , RUST_3500840E57BEA598 , REFERENCE_3500840E57BEA598 , NATIVE_BC5132D8A359BF3B , RUST_BC5132D8A359BF3B , REFERENCE_BC5132D8A359BF3B , NATIVE_D77D14EFF1F91486 , RUST_D77D14EFF1F91486 , REFERENCE_D77D14EFF1F91486 , NATIVE_93DEB64B0653851A , RUST_93DEB64B0653851A , REFERENCE_93DEB64B0653851A , NATIVE_9ECC5F7D0A4031B6 , RUST_9ECC5F7D0A4031B6 , REFERENCE_9ECC5F7D0A4031B6 , NATIVE_AC89535ABAEE318B , RUST_AC89535ABAEE318B , REFERENCE_AC89535ABAEE318B , NATIVE_BB33B662FE96F8A4 , RUST_BB33B662FE96F8A4 , REFERENCE_BB33B662FE96F8A4 , NATIVE_E6A4FA7BE60F5E8A , RUST_E6A4FA7BE60F5E8A , REFERENCE_E6A4FA7BE60F5E8A , NATIVE_3C8F3B83ABF02835 , RUST_3C8F3B83ABF02835 , REFERENCE_3C8F3B83ABF02835 , NATIVE_9223FD156A3E4F0E , RUST_9223FD156A3E4F0E , REFERENCE_9223FD156A3E4F0E , NATIVE_3D425466FB67DB7D , RUST_3D425466FB67DB7D , REFERENCE_3D425466FB67DB7D , NATIVE_BCD2010E23BC04CE , RUST_BCD2010E23BC04CE , REFERENCE_BCD2010E23BC04CE , NATIVE_150E9D7B9BD7C6EF , RUST_150E9D7B9BD7C6EF , REFERENCE_150E9D7B9BD7C6EF , NATIVE_05FD8A47E8DAA63A , RUST_05FD8A47E8DAA63A , REFERENCE_05FD8A47E8DAA63A , NATIVE_62381740A4448210 , RUST_62381740A4448210 , REFERENCE_62381740A4448210 , NATIVE_8FCF01E772700AC6 , RUST_8FCF01E772700AC6 , REFERENCE_8FCF01E772700AC6 , NATIVE_96B70EDB875A38B2 , RUST_96B70EDB875A38B2 , REFERENCE_96B70EDB875A38B2 , NATIVE_9D792584D50505B8 , RUST_9D792584D50505B8 , REFERENCE_9D792584D50505B8 , NATIVE_A2852896340993BE , RUST_A2852896340993BE , REFERENCE_A2852896340993BE , NATIVE_B35F068D97BC90CC , RUST_B35F068D97BC90CC , REFERENCE_B35F068D97BC90CC , NATIVE_F8AB3B3D79EEF513 , RUST_F8AB3B3D79EEF513 , REFERENCE_F8AB3B3D79EEF513 , NATIVE_FF310F10F4E9DC18 , RUST_FF310F10F4E9DC18 , REFERENCE_FF310F10F4E9DC18 , NATIVE_E6699936118AE365 , RUST_E6699936118AE365 , REFERENCE_E6699936118AE365 , NATIVE_64EB36012A6378F0 , RUST_64EB36012A6378F0 , REFERENCE_64EB36012A6378F0 , NATIVE_CD4912221B5460CF , RUST_CD4912221B5460CF , REFERENCE_CD4912221B5460CF , NATIVE_E950C689BEF004C0 , RUST_E950C689BEF004C0 , REFERENCE_E950C689BEF004C0 , NATIVE_DA59746243714EAF , RUST_DA59746243714EAF , REFERENCE_DA59746243714EAF , RUST_066779A200287D72 , REFERENCE_066779A200287D72] , } , } ,);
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
