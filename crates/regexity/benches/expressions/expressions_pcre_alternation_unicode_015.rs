//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_015";
regexity::regex!(
    Native0,
    "; {0,2}(DOOV)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "; {0,2}(DOOV)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "; {0,2}(IMO)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "; {0,2}(IMO)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}(papyre)[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}(papyre)[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "; {0,2}(K-Touch)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "; {0,2}(K-Touch)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "; {0,2}(TCL)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "; {0,2}(TCL)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "; {0,2}(AirTab)[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "; {0,2}(AirTab)[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "; {0,2}(Informer)[ \\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "; {0,2}(Informer)[ \\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "; {0,2}(Q\\-Smart)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "; {0,2}(Q\\-Smart)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "; {0,2}(Panasonic)[_ ]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "; {0,2}(Panasonic)[_ ]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "; {0,2}(Infinix)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "; {0,2}(Infinix)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; {0,2}(GSmart)[ -]([^/]{1,50})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "; {0,2}(GSmart)[ -]([^/]{1,50})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "; {0,2}(BlackBird)[ _](.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "; {0,2}(BlackBird)[ _](.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "; {0,2}(Cloudfone)[ _](Excite)([^ ][^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "; {0,2}(Cloudfone)[ _](Excite)([^ ][^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "; {0,2}(Cynus)[ _](F5|T\\d|.{1,200}?) {0,2}(?:Build|[;/\\)])",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "; {0,2}(Cynus)[ _](F5|T\\d|.{1,200}?) {0,2}(?:Build|[;/\\)])",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "; {0,2}(Allwinner)[ _\\-]?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "; {0,2}(Allwinner)[ _\\-]?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "; {0,2}(MITO)[ _\\-]?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "; {0,2}(MITO)[ _\\-]?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "; {0,2}(ImPAD) ?(\\d+(?:.){0,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "; {0,2}(ImPAD) ?(\\d+(?:.){0,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "; {0,2}(CT)-?(\\d+)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "; {0,2}(CT)-?(\\d+)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "; {0,2}(BioniQ) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "; {0,2}(BioniQ) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "; {0,2}(SmartQ) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "; {0,2}(SmartQ) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "; {0,2}(My)[_]?(Pad)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "; {0,2}(My)[_]?(Pad)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "; {0,2}(My)\\|?(Phone)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "; {0,2}(My)\\|?(Phone)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}(ZiiLABS) (Zii[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; {0,2}(ZiiLABS) (Zii[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "; {0,2}(BB) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "; {0,2}(BB) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "; {0,2}(Broncho) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "; {0,2}(Broncho) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "; {0,2}(Geeksphone) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "; {0,2}(Geeksphone) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}(iOCEAN) ([^/]{1,50})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}(iOCEAN) ([^/]{1,50})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}(Zii)_([^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}(Zii)_([^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "; {0,2}(IBall)(?:[ _]([^;/]{1,100}?)|)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "; {0,2}(IBall)(?:[ _]([^;/]{1,100}?)|)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "; {0,2}([0-9]+BP[EM][^;/]*|Endeavour[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "; {0,2}([0-9]+BP[EM][^;/]*|Endeavour[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "; {0,2}(SKY[ _]|)(IM\\-[AT]\\d{3}[^;/]{1,100}).{0,30} Build/",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "; {0,2}(SKY[ _]|)(IM\\-[AT]\\d{3}[^;/]{1,100}).{0,30} Build/",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "; {0,2}(SAMSUNG[ _\\-]|)(?:SAMSUNG[ _\\-])([^;/]{1,100}) Build",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "; {0,2}(SAMSUNG[ _\\-]|)(?:SAMSUNG[ _\\-])([^;/]{1,100}) Build",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3913usize,
        id: "3d680bb8c2053a3f",
        pattern: "; {0,2}(DOOV)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3950usize,
        id: "4607a2af159b04d6",
        pattern: "; {0,2}(IMO)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4145usize,
        id: "67eca49ee519fd21",
        pattern: "; {0,2}(papyre)[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3982usize,
        id: "69755810889ac91a",
        pattern: "; {0,2}(K-Touch)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4087usize,
        id: "6db80a0f3f7a5fe2",
        pattern: "; {0,2}(TCL)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3893usize,
        id: "719dc3f22799207b",
        pattern: "; {0,2}(AirTab)[ _\\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3977usize,
        id: "83ad376dedae1447",
        pattern: "; {0,2}(Informer)[ \\-]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4043usize,
        id: "b8340d8f5ff80164",
        pattern: "; {0,2}(Q\\-Smart)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4038usize,
        id: "dee195dc8a35686b",
        pattern: "; {0,2}(Panasonic)[_ ]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3976usize,
        id: "f3ee9af1d93057ec",
        pattern: "; {0,2}(Infinix)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3930usize,
        id: "96c79852e7a56c33",
        pattern: "; {0,2}(GSmart)[ -]([^/]{1,50})(?: Build|\\) AppleWebKit)",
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
        index: 3899usize,
        id: "4760016a2e9cc379",
        pattern: "; {0,2}(BlackBird)[ _](.{0,200}?)(?: Build|\\) AppleWebKit)",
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
        index: 3908usize,
        id: "5d1f1e112f698175",
        pattern: "; {0,2}(Cloudfone)[ _](Excite)([^ ][^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3910usize,
        id: "0cb2282d1b2421a9",
        pattern: "; {0,2}(Cynus)[ _](F5|T\\d|.{1,200}?) {0,2}(?:Build|[;/\\)])",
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
        index: 3894usize,
        id: "8418df5c1577f845",
        pattern: "; {0,2}(Allwinner)[ _\\-]?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3997usize,
        id: "da65686c1b43f7ea",
        pattern: "; {0,2}(MITO)[ _\\-]?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3975usize,
        id: "4feaa0d55eead250",
        pattern: "; {0,2}(ImPAD) ?(\\d+(?:.){0,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3906usize,
        id: "70324d38861c9275",
        pattern: "; {0,2}(CT)-?(\\d+)(?: Build|\\) AppleWebKit)",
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
        index: 3898usize,
        id: "a01d70de87785df7",
        pattern: "; {0,2}(BioniQ) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4066usize,
        id: "cc28650b8f13dfad",
        pattern: "; {0,2}(SmartQ) ?([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4013usize,
        id: "653c3280ea49040d",
        pattern: "; {0,2}(My)[_]?(Pad)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4014usize,
        id: "a4524a076f1665c5",
        pattern: "; {0,2}(My)\\|?(Phone)[ _]([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4113usize,
        id: "c0dddf19e6f2c10b",
        pattern: "; {0,2}(ZiiLABS) (Zii[^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 3895usize,
        id: "470121990ce51f52",
        pattern: "; {0,2}(BB) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3901usize,
        id: "4800fad0e2635b09",
        pattern: "; {0,2}(Broncho) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3935usize,
        id: "c978812bc0203b15",
        pattern: "; {0,2}(Geeksphone) ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4138usize,
        id: "af6761fb4da6e8a5",
        pattern: "; {0,2}(iOCEAN) ([^/]{1,50})(?: Build|\\) AppleWebKit)",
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
        index: 4112usize,
        id: "0193eb14d208323a",
        pattern: "; {0,2}(Zii)_([^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 3948usize,
        id: "947411bb51ff9063",
        pattern: "; {0,2}(IBall)(?:[ _]([^;/]{1,100}?)|)(?: Build|\\) AppleWebKit)",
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
        index: 4115usize,
        id: "0807fc53da66eb25",
        pattern: "; {0,2}([0-9]+BP[EM][^;/]*|Endeavour[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4057usize,
        id: "de6a2b2db6c7c677",
        pattern: "; {0,2}(SKY[ _]|)(IM\\-[AT]\\d{3}[^;/]{1,100}).{0,30} Build/",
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
        index: 4049usize,
        id: "1c6de814529acaba",
        pattern: "; {0,2}(SAMSUNG[ _\\-]|)(?:SAMSUNG[ _\\-])([^;/]{1,100}) Build",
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
    fn setup_native_3d680bb8c2053a3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D680BB8C2053A3F,
        GROUP_NAME,
        "count_pcre_0_2_doov_1_3d680bb8c2053a3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d680bb8c2053a3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d680bb8c2053a3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d680bb8c2053a3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d680bb8c2053a3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d680bb8c2053a3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d680bb8c2053a3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d680bb8c2053a3f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d680bb8c2053a3f)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d680bb8c2053a3f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d680bb8c2053a3f)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d680bb8c2053a3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d680bb8c2053a3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d680bb8c2053a3f)]
    fn native_3d680bb8c2053a3f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d680bb8c2053a3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d680bb8c2053a3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D680BB8C2053A3F,
        GROUP_NAME,
        "count_rust_0_2_doov_1_3d680bb8c2053a3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d680bb8c2053a3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d680bb8c2053a3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d680bb8c2053a3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d680bb8c2053a3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d680bb8c2053a3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d680bb8c2053a3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d680bb8c2053a3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d680bb8c2053a3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d680bb8c2053a3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d680bb8c2053a3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d680bb8c2053a3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d680bb8c2053a3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d680bb8c2053a3f)]
    fn rust_3d680bb8c2053a3f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d680bb8c2053a3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d680bb8c2053a3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D680BB8C2053A3F,
        GROUP_NAME,
        "count_rust_0_2_doov_1_3d680bb8c2053a3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d680bb8c2053a3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d680bb8c2053a3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d680bb8c2053a3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d680bb8c2053a3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d680bb8c2053a3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d680bb8c2053a3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d680bb8c2053a3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d680bb8c2053a3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d680bb8c2053a3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d680bb8c2053a3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d680bb8c2053a3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d680bb8c2053a3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d680bb8c2053a3f)]
    fn reference_3d680bb8c2053a3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d680bb8c2053a3f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4607a2af159b04d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4607A2AF159B04D6,
        GROUP_NAME,
        "count_pcre_0_2_imo_1_4607a2af159b04d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4607a2af159b04d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4607a2af159b04d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4607a2af159b04d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4607a2af159b04d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4607a2af159b04d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4607a2af159b04d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4607a2af159b04d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4607a2af159b04d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_4607a2af159b04d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4607a2af159b04d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_4607a2af159b04d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4607a2af159b04d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4607a2af159b04d6)]
    fn native_4607a2af159b04d6(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4607a2af159b04d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4607a2af159b04d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4607A2AF159B04D6,
        GROUP_NAME,
        "count_rust_0_2_imo_1_4607a2af159b04d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4607a2af159b04d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4607a2af159b04d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4607a2af159b04d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4607a2af159b04d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4607a2af159b04d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4607a2af159b04d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4607a2af159b04d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4607a2af159b04d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4607a2af159b04d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4607a2af159b04d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4607a2af159b04d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4607a2af159b04d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4607a2af159b04d6)]
    fn rust_4607a2af159b04d6(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4607a2af159b04d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4607a2af159b04d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4607A2AF159B04D6,
        GROUP_NAME,
        "count_rust_0_2_imo_1_4607a2af159b04d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4607a2af159b04d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4607a2af159b04d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4607a2af159b04d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4607a2af159b04d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4607a2af159b04d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4607a2af159b04d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4607a2af159b04d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4607a2af159b04d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4607a2af159b04d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4607a2af159b04d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4607a2af159b04d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4607a2af159b04d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4607a2af159b04d6)]
    fn reference_4607a2af159b04d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4607a2af159b04d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67eca49ee519fd21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67ECA49EE519FD21,
        GROUP_NAME,
        "count_pcre_0_2_papyre_1_67eca49ee519fd21"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67eca49ee519fd21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67eca49ee519fd21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67eca49ee519fd21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67eca49ee519fd21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67eca49ee519fd21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67eca49ee519fd21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67eca49ee519fd21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67eca49ee519fd21)]
    #[bench::space_run(args = (8usize), setup = setup_native_67eca49ee519fd21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67eca49ee519fd21)]
    #[bench::alternating(args = (10usize), setup = setup_native_67eca49ee519fd21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67eca49ee519fd21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67eca49ee519fd21)]
    fn native_67eca49ee519fd21(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67eca49ee519fd21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67eca49ee519fd21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67ECA49EE519FD21,
        GROUP_NAME,
        "count_rust_0_2_papyre_1_67eca49ee519fd21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67eca49ee519fd21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67eca49ee519fd21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67eca49ee519fd21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67eca49ee519fd21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67eca49ee519fd21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67eca49ee519fd21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67eca49ee519fd21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67eca49ee519fd21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67eca49ee519fd21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67eca49ee519fd21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67eca49ee519fd21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67eca49ee519fd21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67eca49ee519fd21)]
    fn rust_67eca49ee519fd21(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67eca49ee519fd21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67eca49ee519fd21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67ECA49EE519FD21,
        GROUP_NAME,
        "count_rust_0_2_papyre_1_67eca49ee519fd21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67eca49ee519fd21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67eca49ee519fd21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67eca49ee519fd21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67eca49ee519fd21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67eca49ee519fd21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67eca49ee519fd21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67eca49ee519fd21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67eca49ee519fd21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67eca49ee519fd21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67eca49ee519fd21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67eca49ee519fd21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67eca49ee519fd21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67eca49ee519fd21)]
    fn reference_67eca49ee519fd21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67eca49ee519fd21"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69755810889ac91a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69755810889AC91A,
        GROUP_NAME,
        "count_pcre_0_2_k_touch_69755810889ac91a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69755810889ac91a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69755810889ac91a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69755810889ac91a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69755810889ac91a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69755810889ac91a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69755810889ac91a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69755810889ac91a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69755810889ac91a)]
    #[bench::space_run(args = (8usize), setup = setup_native_69755810889ac91a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69755810889ac91a)]
    #[bench::alternating(args = (10usize), setup = setup_native_69755810889ac91a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69755810889ac91a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69755810889ac91a)]
    fn native_69755810889ac91a(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69755810889ac91a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69755810889ac91a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69755810889AC91A,
        GROUP_NAME,
        "count_rust_0_2_k_touch_69755810889ac91a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69755810889ac91a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69755810889ac91a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69755810889ac91a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69755810889ac91a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69755810889ac91a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69755810889ac91a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69755810889ac91a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69755810889ac91a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69755810889ac91a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69755810889ac91a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69755810889ac91a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69755810889ac91a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69755810889ac91a)]
    fn rust_69755810889ac91a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69755810889ac91a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69755810889ac91a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69755810889AC91A,
        GROUP_NAME,
        "count_rust_0_2_k_touch_69755810889ac91a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69755810889ac91a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69755810889ac91a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69755810889ac91a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69755810889ac91a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69755810889ac91a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69755810889ac91a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69755810889ac91a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69755810889ac91a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69755810889ac91a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69755810889ac91a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69755810889ac91a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69755810889ac91a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69755810889ac91a)]
    fn reference_69755810889ac91a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69755810889ac91a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6db80a0f3f7a5fe2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6DB80A0F3F7A5FE2,
        GROUP_NAME,
        "count_pcre_0_2_tcl_1_6db80a0f3f7a5fe2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6db80a0f3f7a5fe2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6db80a0f3f7a5fe2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6db80a0f3f7a5fe2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6db80a0f3f7a5fe2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6db80a0f3f7a5fe2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6db80a0f3f7a5fe2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6db80a0f3f7a5fe2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6db80a0f3f7a5fe2)]
    #[bench::space_run(args = (8usize), setup = setup_native_6db80a0f3f7a5fe2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6db80a0f3f7a5fe2)]
    #[bench::alternating(args = (10usize), setup = setup_native_6db80a0f3f7a5fe2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6db80a0f3f7a5fe2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6db80a0f3f7a5fe2)]
    fn native_6db80a0f3f7a5fe2(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6db80a0f3f7a5fe2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6db80a0f3f7a5fe2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DB80A0F3F7A5FE2,
        GROUP_NAME,
        "count_rust_0_2_tcl_1_6db80a0f3f7a5fe2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6db80a0f3f7a5fe2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6db80a0f3f7a5fe2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6db80a0f3f7a5fe2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6db80a0f3f7a5fe2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6db80a0f3f7a5fe2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6db80a0f3f7a5fe2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6db80a0f3f7a5fe2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6db80a0f3f7a5fe2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6db80a0f3f7a5fe2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6db80a0f3f7a5fe2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6db80a0f3f7a5fe2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6db80a0f3f7a5fe2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6db80a0f3f7a5fe2)]
    fn rust_6db80a0f3f7a5fe2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6db80a0f3f7a5fe2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6db80a0f3f7a5fe2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DB80A0F3F7A5FE2,
        GROUP_NAME,
        "count_rust_0_2_tcl_1_6db80a0f3f7a5fe2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6db80a0f3f7a5fe2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6db80a0f3f7a5fe2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6db80a0f3f7a5fe2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6db80a0f3f7a5fe2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6db80a0f3f7a5fe2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6db80a0f3f7a5fe2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6db80a0f3f7a5fe2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6db80a0f3f7a5fe2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6db80a0f3f7a5fe2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6db80a0f3f7a5fe2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6db80a0f3f7a5fe2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6db80a0f3f7a5fe2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6db80a0f3f7a5fe2)]
    fn reference_6db80a0f3f7a5fe2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6db80a0f3f7a5fe2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_719dc3f22799207b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_719DC3F22799207B,
        GROUP_NAME,
        "count_pcre_0_2_airtab_1_719dc3f22799207b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_719dc3f22799207b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_719dc3f22799207b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_719dc3f22799207b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_719dc3f22799207b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_719dc3f22799207b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_719dc3f22799207b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_719dc3f22799207b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_719dc3f22799207b)]
    #[bench::space_run(args = (8usize), setup = setup_native_719dc3f22799207b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_719dc3f22799207b)]
    #[bench::alternating(args = (10usize), setup = setup_native_719dc3f22799207b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_719dc3f22799207b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_719dc3f22799207b)]
    fn native_719dc3f22799207b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_719dc3f22799207b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_719dc3f22799207b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_719DC3F22799207B,
        GROUP_NAME,
        "count_rust_0_2_airtab_1_719dc3f22799207b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_719dc3f22799207b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_719dc3f22799207b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_719dc3f22799207b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_719dc3f22799207b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_719dc3f22799207b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_719dc3f22799207b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_719dc3f22799207b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_719dc3f22799207b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_719dc3f22799207b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_719dc3f22799207b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_719dc3f22799207b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_719dc3f22799207b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_719dc3f22799207b)]
    fn rust_719dc3f22799207b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_719dc3f22799207b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_719dc3f22799207b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_719DC3F22799207B,
        GROUP_NAME,
        "count_rust_0_2_airtab_1_719dc3f22799207b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_719dc3f22799207b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_719dc3f22799207b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_719dc3f22799207b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_719dc3f22799207b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_719dc3f22799207b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_719dc3f22799207b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_719dc3f22799207b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_719dc3f22799207b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_719dc3f22799207b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_719dc3f22799207b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_719dc3f22799207b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_719dc3f22799207b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_719dc3f22799207b)]
    fn reference_719dc3f22799207b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_719dc3f22799207b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83ad376dedae1447(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_83AD376DEDAE1447,
        GROUP_NAME,
        "count_pcre_0_2_informer_1_83ad376dedae1447"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_83ad376dedae1447)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83ad376dedae1447)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83ad376dedae1447)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83ad376dedae1447)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83ad376dedae1447)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83ad376dedae1447)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83ad376dedae1447)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83ad376dedae1447)]
    #[bench::space_run(args = (8usize), setup = setup_native_83ad376dedae1447)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83ad376dedae1447)]
    #[bench::alternating(args = (10usize), setup = setup_native_83ad376dedae1447)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83ad376dedae1447)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83ad376dedae1447)]
    fn native_83ad376dedae1447(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83ad376dedae1447"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83ad376dedae1447(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83AD376DEDAE1447,
        GROUP_NAME,
        "count_rust_0_2_informer_1_83ad376dedae1447"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83ad376dedae1447)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83ad376dedae1447)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83ad376dedae1447)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83ad376dedae1447)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83ad376dedae1447)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83ad376dedae1447)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83ad376dedae1447)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83ad376dedae1447)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83ad376dedae1447)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83ad376dedae1447)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83ad376dedae1447)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83ad376dedae1447)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83ad376dedae1447)]
    fn rust_83ad376dedae1447(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83ad376dedae1447"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83ad376dedae1447(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83AD376DEDAE1447,
        GROUP_NAME,
        "count_rust_0_2_informer_1_83ad376dedae1447"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83ad376dedae1447)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83ad376dedae1447)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83ad376dedae1447)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83ad376dedae1447)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83ad376dedae1447)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83ad376dedae1447)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83ad376dedae1447)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83ad376dedae1447)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83ad376dedae1447)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83ad376dedae1447)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83ad376dedae1447)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83ad376dedae1447)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83ad376dedae1447)]
    fn reference_83ad376dedae1447(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83ad376dedae1447"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8340d8f5ff80164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8340D8F5FF80164,
        GROUP_NAME,
        "count_pcre_0_2_q_smart_b8340d8f5ff80164"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8340d8f5ff80164)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8340d8f5ff80164)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8340d8f5ff80164)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8340d8f5ff80164)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8340d8f5ff80164)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8340d8f5ff80164)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8340d8f5ff80164)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8340d8f5ff80164)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8340d8f5ff80164)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8340d8f5ff80164)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8340d8f5ff80164)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8340d8f5ff80164)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8340d8f5ff80164)]
    fn native_b8340d8f5ff80164(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8340d8f5ff80164"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8340d8f5ff80164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8340D8F5FF80164,
        GROUP_NAME,
        "count_rust_0_2_q_smart_b8340d8f5ff80164"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8340d8f5ff80164)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8340d8f5ff80164)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8340d8f5ff80164)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8340d8f5ff80164)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8340d8f5ff80164)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8340d8f5ff80164)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8340d8f5ff80164)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8340d8f5ff80164)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8340d8f5ff80164)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8340d8f5ff80164)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8340d8f5ff80164)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8340d8f5ff80164)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8340d8f5ff80164)]
    fn rust_b8340d8f5ff80164(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8340d8f5ff80164"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8340d8f5ff80164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8340D8F5FF80164,
        GROUP_NAME,
        "count_rust_0_2_q_smart_b8340d8f5ff80164"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8340d8f5ff80164)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8340d8f5ff80164)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8340d8f5ff80164)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8340d8f5ff80164)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8340d8f5ff80164)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8340d8f5ff80164)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8340d8f5ff80164)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8340d8f5ff80164)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8340d8f5ff80164)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8340d8f5ff80164)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8340d8f5ff80164)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8340d8f5ff80164)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8340d8f5ff80164)]
    fn reference_b8340d8f5ff80164(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8340d8f5ff80164"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dee195dc8a35686b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DEE195DC8A35686B,
        GROUP_NAME,
        "count_pcre_0_2_panasonic_1_dee195dc8a35686b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dee195dc8a35686b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dee195dc8a35686b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dee195dc8a35686b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dee195dc8a35686b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dee195dc8a35686b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dee195dc8a35686b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dee195dc8a35686b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dee195dc8a35686b)]
    #[bench::space_run(args = (8usize), setup = setup_native_dee195dc8a35686b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dee195dc8a35686b)]
    #[bench::alternating(args = (10usize), setup = setup_native_dee195dc8a35686b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dee195dc8a35686b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dee195dc8a35686b)]
    fn native_dee195dc8a35686b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dee195dc8a35686b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dee195dc8a35686b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DEE195DC8A35686B,
        GROUP_NAME,
        "count_rust_0_2_panasonic_1_dee195dc8a35686b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dee195dc8a35686b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dee195dc8a35686b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dee195dc8a35686b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dee195dc8a35686b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dee195dc8a35686b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dee195dc8a35686b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dee195dc8a35686b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dee195dc8a35686b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dee195dc8a35686b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dee195dc8a35686b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dee195dc8a35686b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dee195dc8a35686b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dee195dc8a35686b)]
    fn rust_dee195dc8a35686b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dee195dc8a35686b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dee195dc8a35686b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEE195DC8A35686B,
        GROUP_NAME,
        "count_rust_0_2_panasonic_1_dee195dc8a35686b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dee195dc8a35686b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dee195dc8a35686b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dee195dc8a35686b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dee195dc8a35686b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dee195dc8a35686b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dee195dc8a35686b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dee195dc8a35686b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dee195dc8a35686b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dee195dc8a35686b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dee195dc8a35686b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dee195dc8a35686b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dee195dc8a35686b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dee195dc8a35686b)]
    fn reference_dee195dc8a35686b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dee195dc8a35686b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3ee9af1d93057ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3EE9AF1D93057EC,
        GROUP_NAME,
        "count_pcre_0_2_infinix_1_f3ee9af1d93057ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3ee9af1d93057ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3ee9af1d93057ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3ee9af1d93057ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3ee9af1d93057ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3ee9af1d93057ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3ee9af1d93057ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3ee9af1d93057ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3ee9af1d93057ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3ee9af1d93057ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3ee9af1d93057ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3ee9af1d93057ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3ee9af1d93057ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3ee9af1d93057ec)]
    fn native_f3ee9af1d93057ec(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3ee9af1d93057ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3ee9af1d93057ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3EE9AF1D93057EC,
        GROUP_NAME,
        "count_rust_0_2_infinix_1_f3ee9af1d93057ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3ee9af1d93057ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3ee9af1d93057ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3ee9af1d93057ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3ee9af1d93057ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3ee9af1d93057ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3ee9af1d93057ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3ee9af1d93057ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3ee9af1d93057ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3ee9af1d93057ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3ee9af1d93057ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3ee9af1d93057ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3ee9af1d93057ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3ee9af1d93057ec)]
    fn rust_f3ee9af1d93057ec(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3ee9af1d93057ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3ee9af1d93057ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3EE9AF1D93057EC,
        GROUP_NAME,
        "count_rust_0_2_infinix_1_f3ee9af1d93057ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3ee9af1d93057ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3ee9af1d93057ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3ee9af1d93057ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3ee9af1d93057ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3ee9af1d93057ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3ee9af1d93057ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3ee9af1d93057ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3ee9af1d93057ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3ee9af1d93057ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3ee9af1d93057ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3ee9af1d93057ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3ee9af1d93057ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3ee9af1d93057ec)]
    fn reference_f3ee9af1d93057ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3ee9af1d93057ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96c79852e7a56c33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96C79852E7A56C33,
        GROUP_NAME,
        "count_pcre_0_2_gsmart_1_96c79852e7a56c33"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96c79852e7a56c33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96c79852e7a56c33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96c79852e7a56c33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96c79852e7a56c33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96c79852e7a56c33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96c79852e7a56c33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96c79852e7a56c33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96c79852e7a56c33)]
    #[bench::space_run(args = (8usize), setup = setup_native_96c79852e7a56c33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96c79852e7a56c33)]
    #[bench::alternating(args = (10usize), setup = setup_native_96c79852e7a56c33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96c79852e7a56c33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96c79852e7a56c33)]
    fn native_96c79852e7a56c33(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96c79852e7a56c33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96c79852e7a56c33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96C79852E7A56C33,
        GROUP_NAME,
        "count_rust_0_2_gsmart_1_96c79852e7a56c33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96c79852e7a56c33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96c79852e7a56c33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96c79852e7a56c33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96c79852e7a56c33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96c79852e7a56c33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96c79852e7a56c33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96c79852e7a56c33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96c79852e7a56c33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96c79852e7a56c33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96c79852e7a56c33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96c79852e7a56c33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96c79852e7a56c33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96c79852e7a56c33)]
    fn rust_96c79852e7a56c33(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96c79852e7a56c33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96c79852e7a56c33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96C79852E7A56C33,
        GROUP_NAME,
        "count_rust_0_2_gsmart_1_96c79852e7a56c33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96c79852e7a56c33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96c79852e7a56c33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96c79852e7a56c33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96c79852e7a56c33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96c79852e7a56c33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96c79852e7a56c33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96c79852e7a56c33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96c79852e7a56c33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96c79852e7a56c33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96c79852e7a56c33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96c79852e7a56c33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96c79852e7a56c33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96c79852e7a56c33)]
    fn reference_96c79852e7a56c33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96c79852e7a56c33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4760016a2e9cc379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4760016A2E9CC379,
        GROUP_NAME,
        "count_pcre_0_2_blackbird_0_4760016a2e9cc379"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4760016a2e9cc379)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4760016a2e9cc379)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4760016a2e9cc379)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4760016a2e9cc379)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4760016a2e9cc379)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4760016a2e9cc379)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4760016a2e9cc379)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4760016a2e9cc379)]
    #[bench::space_run(args = (8usize), setup = setup_native_4760016a2e9cc379)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4760016a2e9cc379)]
    #[bench::alternating(args = (10usize), setup = setup_native_4760016a2e9cc379)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4760016a2e9cc379)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4760016a2e9cc379)]
    fn native_4760016a2e9cc379(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4760016a2e9cc379"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4760016a2e9cc379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4760016A2E9CC379,
        GROUP_NAME,
        "count_rust_0_2_blackbird_0_4760016a2e9cc379"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4760016a2e9cc379)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4760016a2e9cc379)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4760016a2e9cc379)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4760016a2e9cc379)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4760016a2e9cc379)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4760016a2e9cc379)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4760016a2e9cc379)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4760016a2e9cc379)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4760016a2e9cc379)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4760016a2e9cc379)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4760016a2e9cc379)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4760016a2e9cc379)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4760016a2e9cc379)]
    fn rust_4760016a2e9cc379(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4760016a2e9cc379"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4760016a2e9cc379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4760016A2E9CC379,
        GROUP_NAME,
        "count_rust_0_2_blackbird_0_4760016a2e9cc379"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4760016a2e9cc379)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4760016a2e9cc379)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4760016a2e9cc379)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4760016a2e9cc379)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4760016a2e9cc379)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4760016a2e9cc379)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4760016a2e9cc379)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4760016a2e9cc379)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4760016a2e9cc379)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4760016a2e9cc379)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4760016a2e9cc379)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4760016a2e9cc379)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4760016a2e9cc379)]
    fn reference_4760016a2e9cc379(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4760016a2e9cc379"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d1f1e112f698175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D1F1E112F698175,
        GROUP_NAME,
        "count_pcre_0_2_cloudfone_excite_5d1f1e112f698175"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d1f1e112f698175)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d1f1e112f698175)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d1f1e112f698175)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d1f1e112f698175)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d1f1e112f698175)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d1f1e112f698175)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d1f1e112f698175)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d1f1e112f698175)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d1f1e112f698175)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d1f1e112f698175)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d1f1e112f698175)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d1f1e112f698175)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d1f1e112f698175)]
    fn native_5d1f1e112f698175(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d1f1e112f698175"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d1f1e112f698175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D1F1E112F698175,
        GROUP_NAME,
        "count_rust_0_2_cloudfone_excite_5d1f1e112f698175"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d1f1e112f698175)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d1f1e112f698175)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d1f1e112f698175)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d1f1e112f698175)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d1f1e112f698175)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d1f1e112f698175)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d1f1e112f698175)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d1f1e112f698175)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d1f1e112f698175)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d1f1e112f698175)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d1f1e112f698175)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d1f1e112f698175)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d1f1e112f698175)]
    fn rust_5d1f1e112f698175(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d1f1e112f698175"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d1f1e112f698175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D1F1E112F698175,
        GROUP_NAME,
        "count_rust_0_2_cloudfone_excite_5d1f1e112f698175"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d1f1e112f698175)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d1f1e112f698175)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d1f1e112f698175)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d1f1e112f698175)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d1f1e112f698175)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d1f1e112f698175)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d1f1e112f698175)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d1f1e112f698175)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d1f1e112f698175)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d1f1e112f698175)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d1f1e112f698175)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d1f1e112f698175)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d1f1e112f698175)]
    fn reference_5d1f1e112f698175(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d1f1e112f698175"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cb2282d1b2421a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CB2282D1B2421A9,
        GROUP_NAME,
        "count_pcre_0_2_cynus_f5_0cb2282d1b2421a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0cb2282d1b2421a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cb2282d1b2421a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cb2282d1b2421a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cb2282d1b2421a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cb2282d1b2421a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cb2282d1b2421a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cb2282d1b2421a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cb2282d1b2421a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cb2282d1b2421a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cb2282d1b2421a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cb2282d1b2421a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cb2282d1b2421a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cb2282d1b2421a9)]
    fn native_0cb2282d1b2421a9(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cb2282d1b2421a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cb2282d1b2421a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CB2282D1B2421A9,
        GROUP_NAME,
        "count_rust_0_2_cynus_f5_0cb2282d1b2421a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0cb2282d1b2421a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cb2282d1b2421a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cb2282d1b2421a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cb2282d1b2421a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cb2282d1b2421a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cb2282d1b2421a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cb2282d1b2421a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cb2282d1b2421a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cb2282d1b2421a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cb2282d1b2421a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cb2282d1b2421a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cb2282d1b2421a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cb2282d1b2421a9)]
    fn rust_0cb2282d1b2421a9(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cb2282d1b2421a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cb2282d1b2421a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CB2282D1B2421A9,
        GROUP_NAME,
        "count_rust_0_2_cynus_f5_0cb2282d1b2421a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cb2282d1b2421a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cb2282d1b2421a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cb2282d1b2421a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cb2282d1b2421a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cb2282d1b2421a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cb2282d1b2421a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cb2282d1b2421a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cb2282d1b2421a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cb2282d1b2421a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cb2282d1b2421a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cb2282d1b2421a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cb2282d1b2421a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cb2282d1b2421a9)]
    fn reference_0cb2282d1b2421a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cb2282d1b2421a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8418df5c1577f845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8418DF5C1577F845,
        GROUP_NAME,
        "count_pcre_0_2_allwinner_1_8418df5c1577f845"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8418df5c1577f845)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8418df5c1577f845)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8418df5c1577f845)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8418df5c1577f845)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8418df5c1577f845)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8418df5c1577f845)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8418df5c1577f845)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8418df5c1577f845)]
    #[bench::space_run(args = (8usize), setup = setup_native_8418df5c1577f845)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8418df5c1577f845)]
    #[bench::alternating(args = (10usize), setup = setup_native_8418df5c1577f845)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8418df5c1577f845)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8418df5c1577f845)]
    fn native_8418df5c1577f845(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8418df5c1577f845"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8418df5c1577f845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8418DF5C1577F845,
        GROUP_NAME,
        "count_rust_0_2_allwinner_1_8418df5c1577f845"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8418df5c1577f845)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8418df5c1577f845)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8418df5c1577f845)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8418df5c1577f845)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8418df5c1577f845)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8418df5c1577f845)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8418df5c1577f845)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8418df5c1577f845)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8418df5c1577f845)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8418df5c1577f845)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8418df5c1577f845)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8418df5c1577f845)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8418df5c1577f845)]
    fn rust_8418df5c1577f845(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8418df5c1577f845"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8418df5c1577f845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8418DF5C1577F845,
        GROUP_NAME,
        "count_rust_0_2_allwinner_1_8418df5c1577f845"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8418df5c1577f845)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8418df5c1577f845)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8418df5c1577f845)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8418df5c1577f845)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8418df5c1577f845)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8418df5c1577f845)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8418df5c1577f845)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8418df5c1577f845)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8418df5c1577f845)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8418df5c1577f845)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8418df5c1577f845)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8418df5c1577f845)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8418df5c1577f845)]
    fn reference_8418df5c1577f845(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8418df5c1577f845"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da65686c1b43f7ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA65686C1B43F7EA,
        GROUP_NAME,
        "count_pcre_0_2_mito_1_da65686c1b43f7ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da65686c1b43f7ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da65686c1b43f7ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da65686c1b43f7ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da65686c1b43f7ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da65686c1b43f7ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da65686c1b43f7ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da65686c1b43f7ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da65686c1b43f7ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_da65686c1b43f7ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da65686c1b43f7ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_da65686c1b43f7ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da65686c1b43f7ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da65686c1b43f7ea)]
    fn native_da65686c1b43f7ea(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da65686c1b43f7ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da65686c1b43f7ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA65686C1B43F7EA,
        GROUP_NAME,
        "count_rust_0_2_mito_1_da65686c1b43f7ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da65686c1b43f7ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da65686c1b43f7ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da65686c1b43f7ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da65686c1b43f7ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da65686c1b43f7ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da65686c1b43f7ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da65686c1b43f7ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da65686c1b43f7ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da65686c1b43f7ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da65686c1b43f7ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da65686c1b43f7ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da65686c1b43f7ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da65686c1b43f7ea)]
    fn rust_da65686c1b43f7ea(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da65686c1b43f7ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da65686c1b43f7ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA65686C1B43F7EA,
        GROUP_NAME,
        "count_rust_0_2_mito_1_da65686c1b43f7ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da65686c1b43f7ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da65686c1b43f7ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da65686c1b43f7ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da65686c1b43f7ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da65686c1b43f7ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da65686c1b43f7ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da65686c1b43f7ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da65686c1b43f7ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da65686c1b43f7ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da65686c1b43f7ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da65686c1b43f7ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da65686c1b43f7ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da65686c1b43f7ea)]
    fn reference_da65686c1b43f7ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da65686c1b43f7ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4feaa0d55eead250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FEAA0D55EEAD250,
        GROUP_NAME,
        "count_pcre_0_2_impad_d_4feaa0d55eead250"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4feaa0d55eead250)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4feaa0d55eead250)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4feaa0d55eead250)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4feaa0d55eead250)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4feaa0d55eead250)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4feaa0d55eead250)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4feaa0d55eead250)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4feaa0d55eead250)]
    #[bench::space_run(args = (8usize), setup = setup_native_4feaa0d55eead250)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4feaa0d55eead250)]
    #[bench::alternating(args = (10usize), setup = setup_native_4feaa0d55eead250)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4feaa0d55eead250)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4feaa0d55eead250)]
    fn native_4feaa0d55eead250(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4feaa0d55eead250"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4feaa0d55eead250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FEAA0D55EEAD250,
        GROUP_NAME,
        "count_rust_0_2_impad_d_4feaa0d55eead250"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4feaa0d55eead250)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4feaa0d55eead250)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4feaa0d55eead250)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4feaa0d55eead250)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4feaa0d55eead250)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4feaa0d55eead250)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4feaa0d55eead250)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4feaa0d55eead250)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4feaa0d55eead250)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4feaa0d55eead250)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4feaa0d55eead250)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4feaa0d55eead250)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4feaa0d55eead250)]
    fn rust_4feaa0d55eead250(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4feaa0d55eead250"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4feaa0d55eead250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FEAA0D55EEAD250,
        GROUP_NAME,
        "count_rust_0_2_impad_d_4feaa0d55eead250"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4feaa0d55eead250)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4feaa0d55eead250)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4feaa0d55eead250)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4feaa0d55eead250)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4feaa0d55eead250)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4feaa0d55eead250)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4feaa0d55eead250)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4feaa0d55eead250)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4feaa0d55eead250)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4feaa0d55eead250)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4feaa0d55eead250)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4feaa0d55eead250)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4feaa0d55eead250)]
    fn reference_4feaa0d55eead250(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4feaa0d55eead250"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70324d38861c9275(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70324D38861C9275,
        GROUP_NAME,
        "count_pcre_0_2_ct_d_70324d38861c9275"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70324d38861c9275)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70324d38861c9275)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70324d38861c9275)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70324d38861c9275)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70324d38861c9275)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70324d38861c9275)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70324d38861c9275)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70324d38861c9275)]
    #[bench::space_run(args = (8usize), setup = setup_native_70324d38861c9275)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70324d38861c9275)]
    #[bench::alternating(args = (10usize), setup = setup_native_70324d38861c9275)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70324d38861c9275)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70324d38861c9275)]
    fn native_70324d38861c9275(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70324d38861c9275"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70324d38861c9275(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70324D38861C9275,
        GROUP_NAME,
        "count_rust_0_2_ct_d_70324d38861c9275"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70324d38861c9275)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70324d38861c9275)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70324d38861c9275)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70324d38861c9275)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70324d38861c9275)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70324d38861c9275)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70324d38861c9275)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70324d38861c9275)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70324d38861c9275)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70324d38861c9275)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70324d38861c9275)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70324d38861c9275)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70324d38861c9275)]
    fn rust_70324d38861c9275(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70324d38861c9275"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70324d38861c9275(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70324D38861C9275,
        GROUP_NAME,
        "count_rust_0_2_ct_d_70324d38861c9275"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70324d38861c9275)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70324d38861c9275)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70324d38861c9275)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70324d38861c9275)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70324d38861c9275)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70324d38861c9275)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70324d38861c9275)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70324d38861c9275)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70324d38861c9275)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70324d38861c9275)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70324d38861c9275)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70324d38861c9275)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70324d38861c9275)]
    fn reference_70324d38861c9275(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70324d38861c9275"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a01d70de87785df7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A01D70DE87785DF7,
        GROUP_NAME,
        "count_pcre_0_2_bioniq_1_a01d70de87785df7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a01d70de87785df7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a01d70de87785df7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a01d70de87785df7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a01d70de87785df7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a01d70de87785df7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a01d70de87785df7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a01d70de87785df7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a01d70de87785df7)]
    #[bench::space_run(args = (8usize), setup = setup_native_a01d70de87785df7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a01d70de87785df7)]
    #[bench::alternating(args = (10usize), setup = setup_native_a01d70de87785df7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a01d70de87785df7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a01d70de87785df7)]
    fn native_a01d70de87785df7(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a01d70de87785df7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a01d70de87785df7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A01D70DE87785DF7,
        GROUP_NAME,
        "count_rust_0_2_bioniq_1_a01d70de87785df7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a01d70de87785df7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a01d70de87785df7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a01d70de87785df7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a01d70de87785df7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a01d70de87785df7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a01d70de87785df7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a01d70de87785df7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a01d70de87785df7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a01d70de87785df7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a01d70de87785df7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a01d70de87785df7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a01d70de87785df7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a01d70de87785df7)]
    fn rust_a01d70de87785df7(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a01d70de87785df7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a01d70de87785df7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A01D70DE87785DF7,
        GROUP_NAME,
        "count_rust_0_2_bioniq_1_a01d70de87785df7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a01d70de87785df7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a01d70de87785df7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a01d70de87785df7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a01d70de87785df7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a01d70de87785df7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a01d70de87785df7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a01d70de87785df7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a01d70de87785df7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a01d70de87785df7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a01d70de87785df7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a01d70de87785df7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a01d70de87785df7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a01d70de87785df7)]
    fn reference_a01d70de87785df7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a01d70de87785df7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc28650b8f13dfad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC28650B8F13DFAD,
        GROUP_NAME,
        "count_pcre_0_2_smartq_1_cc28650b8f13dfad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc28650b8f13dfad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc28650b8f13dfad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc28650b8f13dfad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc28650b8f13dfad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc28650b8f13dfad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc28650b8f13dfad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc28650b8f13dfad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc28650b8f13dfad)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc28650b8f13dfad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc28650b8f13dfad)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc28650b8f13dfad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc28650b8f13dfad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc28650b8f13dfad)]
    fn native_cc28650b8f13dfad(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc28650b8f13dfad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc28650b8f13dfad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC28650B8F13DFAD,
        GROUP_NAME,
        "count_rust_0_2_smartq_1_cc28650b8f13dfad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc28650b8f13dfad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc28650b8f13dfad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc28650b8f13dfad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc28650b8f13dfad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc28650b8f13dfad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc28650b8f13dfad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc28650b8f13dfad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc28650b8f13dfad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc28650b8f13dfad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc28650b8f13dfad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc28650b8f13dfad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc28650b8f13dfad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc28650b8f13dfad)]
    fn rust_cc28650b8f13dfad(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc28650b8f13dfad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc28650b8f13dfad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC28650B8F13DFAD,
        GROUP_NAME,
        "count_rust_0_2_smartq_1_cc28650b8f13dfad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc28650b8f13dfad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc28650b8f13dfad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc28650b8f13dfad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc28650b8f13dfad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc28650b8f13dfad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc28650b8f13dfad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc28650b8f13dfad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc28650b8f13dfad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc28650b8f13dfad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc28650b8f13dfad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc28650b8f13dfad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc28650b8f13dfad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc28650b8f13dfad)]
    fn reference_cc28650b8f13dfad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc28650b8f13dfad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_653c3280ea49040d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_653C3280EA49040D,
        GROUP_NAME,
        "count_pcre_0_2_my_pad_653c3280ea49040d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_653c3280ea49040d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_653c3280ea49040d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_653c3280ea49040d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_653c3280ea49040d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_653c3280ea49040d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_653c3280ea49040d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_653c3280ea49040d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_653c3280ea49040d)]
    #[bench::space_run(args = (8usize), setup = setup_native_653c3280ea49040d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_653c3280ea49040d)]
    #[bench::alternating(args = (10usize), setup = setup_native_653c3280ea49040d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_653c3280ea49040d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_653c3280ea49040d)]
    fn native_653c3280ea49040d(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_653c3280ea49040d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_653c3280ea49040d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_653C3280EA49040D,
        GROUP_NAME,
        "count_rust_0_2_my_pad_653c3280ea49040d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_653c3280ea49040d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_653c3280ea49040d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_653c3280ea49040d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_653c3280ea49040d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_653c3280ea49040d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_653c3280ea49040d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_653c3280ea49040d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_653c3280ea49040d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_653c3280ea49040d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_653c3280ea49040d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_653c3280ea49040d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_653c3280ea49040d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_653c3280ea49040d)]
    fn rust_653c3280ea49040d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_653c3280ea49040d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_653c3280ea49040d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_653C3280EA49040D,
        GROUP_NAME,
        "count_rust_0_2_my_pad_653c3280ea49040d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_653c3280ea49040d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_653c3280ea49040d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_653c3280ea49040d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_653c3280ea49040d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_653c3280ea49040d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_653c3280ea49040d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_653c3280ea49040d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_653c3280ea49040d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_653c3280ea49040d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_653c3280ea49040d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_653c3280ea49040d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_653c3280ea49040d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_653c3280ea49040d)]
    fn reference_653c3280ea49040d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_653c3280ea49040d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a4524a076f1665c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A4524A076F1665C5,
        GROUP_NAME,
        "count_pcre_0_2_my_phone_a4524a076f1665c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a4524a076f1665c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a4524a076f1665c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a4524a076f1665c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a4524a076f1665c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a4524a076f1665c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a4524a076f1665c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a4524a076f1665c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a4524a076f1665c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_a4524a076f1665c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a4524a076f1665c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_a4524a076f1665c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a4524a076f1665c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a4524a076f1665c5)]
    fn native_a4524a076f1665c5(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a4524a076f1665c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4524a076f1665c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4524A076F1665C5,
        GROUP_NAME,
        "count_rust_0_2_my_phone_a4524a076f1665c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4524a076f1665c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4524a076f1665c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4524a076f1665c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4524a076f1665c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4524a076f1665c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4524a076f1665c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4524a076f1665c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4524a076f1665c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4524a076f1665c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4524a076f1665c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4524a076f1665c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4524a076f1665c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4524a076f1665c5)]
    fn rust_a4524a076f1665c5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4524a076f1665c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4524a076f1665c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4524A076F1665C5,
        GROUP_NAME,
        "count_rust_0_2_my_phone_a4524a076f1665c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4524a076f1665c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4524a076f1665c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4524a076f1665c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4524a076f1665c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4524a076f1665c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4524a076f1665c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4524a076f1665c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4524a076f1665c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4524a076f1665c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4524a076f1665c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4524a076f1665c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4524a076f1665c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4524a076f1665c5)]
    fn reference_a4524a076f1665c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4524a076f1665c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c0dddf19e6f2c10b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C0DDDF19E6F2C10B,
        GROUP_NAME,
        "count_pcre_0_2_ziilabs_zii_c0dddf19e6f2c10b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c0dddf19e6f2c10b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c0dddf19e6f2c10b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c0dddf19e6f2c10b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c0dddf19e6f2c10b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c0dddf19e6f2c10b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c0dddf19e6f2c10b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c0dddf19e6f2c10b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c0dddf19e6f2c10b)]
    #[bench::space_run(args = (8usize), setup = setup_native_c0dddf19e6f2c10b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c0dddf19e6f2c10b)]
    #[bench::alternating(args = (10usize), setup = setup_native_c0dddf19e6f2c10b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c0dddf19e6f2c10b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c0dddf19e6f2c10b)]
    fn native_c0dddf19e6f2c10b(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c0dddf19e6f2c10b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0dddf19e6f2c10b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0DDDF19E6F2C10B,
        GROUP_NAME,
        "count_rust_0_2_ziilabs_zii_c0dddf19e6f2c10b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0dddf19e6f2c10b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0dddf19e6f2c10b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0dddf19e6f2c10b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0dddf19e6f2c10b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0dddf19e6f2c10b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0dddf19e6f2c10b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0dddf19e6f2c10b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0dddf19e6f2c10b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0dddf19e6f2c10b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0dddf19e6f2c10b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0dddf19e6f2c10b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0dddf19e6f2c10b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0dddf19e6f2c10b)]
    fn rust_c0dddf19e6f2c10b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0dddf19e6f2c10b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0dddf19e6f2c10b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0DDDF19E6F2C10B,
        GROUP_NAME,
        "count_rust_0_2_ziilabs_zii_c0dddf19e6f2c10b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0dddf19e6f2c10b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0dddf19e6f2c10b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0dddf19e6f2c10b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0dddf19e6f2c10b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0dddf19e6f2c10b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0dddf19e6f2c10b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0dddf19e6f2c10b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0dddf19e6f2c10b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0dddf19e6f2c10b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0dddf19e6f2c10b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0dddf19e6f2c10b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0dddf19e6f2c10b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0dddf19e6f2c10b)]
    fn reference_c0dddf19e6f2c10b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0dddf19e6f2c10b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_470121990ce51f52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_470121990CE51F52,
        GROUP_NAME,
        "count_pcre_0_2_bb_1_470121990ce51f52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_470121990ce51f52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_470121990ce51f52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_470121990ce51f52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_470121990ce51f52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_470121990ce51f52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_470121990ce51f52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_470121990ce51f52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_470121990ce51f52)]
    #[bench::space_run(args = (8usize), setup = setup_native_470121990ce51f52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_470121990ce51f52)]
    #[bench::alternating(args = (10usize), setup = setup_native_470121990ce51f52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_470121990ce51f52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_470121990ce51f52)]
    fn native_470121990ce51f52(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_470121990ce51f52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_470121990ce51f52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_470121990CE51F52,
        GROUP_NAME,
        "count_rust_0_2_bb_1_470121990ce51f52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_470121990ce51f52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_470121990ce51f52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_470121990ce51f52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_470121990ce51f52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_470121990ce51f52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_470121990ce51f52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_470121990ce51f52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_470121990ce51f52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_470121990ce51f52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_470121990ce51f52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_470121990ce51f52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_470121990ce51f52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_470121990ce51f52)]
    fn rust_470121990ce51f52(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_470121990ce51f52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_470121990ce51f52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_470121990CE51F52,
        GROUP_NAME,
        "count_rust_0_2_bb_1_470121990ce51f52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_470121990ce51f52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_470121990ce51f52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_470121990ce51f52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_470121990ce51f52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_470121990ce51f52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_470121990ce51f52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_470121990ce51f52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_470121990ce51f52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_470121990ce51f52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_470121990ce51f52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_470121990ce51f52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_470121990ce51f52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_470121990ce51f52)]
    fn reference_470121990ce51f52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_470121990ce51f52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4800fad0e2635b09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4800FAD0E2635B09,
        GROUP_NAME,
        "count_pcre_0_2_broncho_1_4800fad0e2635b09"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4800fad0e2635b09)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4800fad0e2635b09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4800fad0e2635b09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4800fad0e2635b09)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4800fad0e2635b09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4800fad0e2635b09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4800fad0e2635b09)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4800fad0e2635b09)]
    #[bench::space_run(args = (8usize), setup = setup_native_4800fad0e2635b09)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4800fad0e2635b09)]
    #[bench::alternating(args = (10usize), setup = setup_native_4800fad0e2635b09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4800fad0e2635b09)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4800fad0e2635b09)]
    fn native_4800fad0e2635b09(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4800fad0e2635b09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4800fad0e2635b09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4800FAD0E2635B09,
        GROUP_NAME,
        "count_rust_0_2_broncho_1_4800fad0e2635b09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4800fad0e2635b09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4800fad0e2635b09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4800fad0e2635b09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4800fad0e2635b09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4800fad0e2635b09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4800fad0e2635b09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4800fad0e2635b09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4800fad0e2635b09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4800fad0e2635b09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4800fad0e2635b09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4800fad0e2635b09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4800fad0e2635b09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4800fad0e2635b09)]
    fn rust_4800fad0e2635b09(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4800fad0e2635b09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4800fad0e2635b09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4800FAD0E2635B09,
        GROUP_NAME,
        "count_rust_0_2_broncho_1_4800fad0e2635b09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4800fad0e2635b09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4800fad0e2635b09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4800fad0e2635b09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4800fad0e2635b09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4800fad0e2635b09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4800fad0e2635b09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4800fad0e2635b09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4800fad0e2635b09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4800fad0e2635b09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4800fad0e2635b09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4800fad0e2635b09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4800fad0e2635b09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4800fad0e2635b09)]
    fn reference_4800fad0e2635b09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4800fad0e2635b09"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c978812bc0203b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C978812BC0203B15,
        GROUP_NAME,
        "count_pcre_0_2_geeksphone_1_c978812bc0203b15"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c978812bc0203b15)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c978812bc0203b15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c978812bc0203b15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c978812bc0203b15)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c978812bc0203b15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c978812bc0203b15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c978812bc0203b15)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c978812bc0203b15)]
    #[bench::space_run(args = (8usize), setup = setup_native_c978812bc0203b15)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c978812bc0203b15)]
    #[bench::alternating(args = (10usize), setup = setup_native_c978812bc0203b15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c978812bc0203b15)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c978812bc0203b15)]
    fn native_c978812bc0203b15(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c978812bc0203b15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c978812bc0203b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C978812BC0203B15,
        GROUP_NAME,
        "count_rust_0_2_geeksphone_1_c978812bc0203b15"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c978812bc0203b15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c978812bc0203b15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c978812bc0203b15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c978812bc0203b15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c978812bc0203b15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c978812bc0203b15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c978812bc0203b15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c978812bc0203b15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c978812bc0203b15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c978812bc0203b15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c978812bc0203b15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c978812bc0203b15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c978812bc0203b15)]
    fn rust_c978812bc0203b15(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c978812bc0203b15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c978812bc0203b15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C978812BC0203B15,
        GROUP_NAME,
        "count_rust_0_2_geeksphone_1_c978812bc0203b15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c978812bc0203b15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c978812bc0203b15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c978812bc0203b15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c978812bc0203b15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c978812bc0203b15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c978812bc0203b15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c978812bc0203b15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c978812bc0203b15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c978812bc0203b15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c978812bc0203b15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c978812bc0203b15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c978812bc0203b15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c978812bc0203b15)]
    fn reference_c978812bc0203b15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c978812bc0203b15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af6761fb4da6e8a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF6761FB4DA6E8A5,
        GROUP_NAME,
        "count_pcre_0_2_iocean_1_af6761fb4da6e8a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af6761fb4da6e8a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af6761fb4da6e8a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af6761fb4da6e8a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af6761fb4da6e8a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af6761fb4da6e8a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af6761fb4da6e8a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af6761fb4da6e8a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af6761fb4da6e8a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_af6761fb4da6e8a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af6761fb4da6e8a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_af6761fb4da6e8a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af6761fb4da6e8a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af6761fb4da6e8a5)]
    fn native_af6761fb4da6e8a5(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af6761fb4da6e8a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af6761fb4da6e8a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF6761FB4DA6E8A5,
        GROUP_NAME,
        "count_rust_0_2_iocean_1_af6761fb4da6e8a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af6761fb4da6e8a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af6761fb4da6e8a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af6761fb4da6e8a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af6761fb4da6e8a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af6761fb4da6e8a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af6761fb4da6e8a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af6761fb4da6e8a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af6761fb4da6e8a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af6761fb4da6e8a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af6761fb4da6e8a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af6761fb4da6e8a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af6761fb4da6e8a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af6761fb4da6e8a5)]
    fn rust_af6761fb4da6e8a5(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af6761fb4da6e8a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af6761fb4da6e8a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF6761FB4DA6E8A5,
        GROUP_NAME,
        "count_rust_0_2_iocean_1_af6761fb4da6e8a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af6761fb4da6e8a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af6761fb4da6e8a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af6761fb4da6e8a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af6761fb4da6e8a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af6761fb4da6e8a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af6761fb4da6e8a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af6761fb4da6e8a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af6761fb4da6e8a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af6761fb4da6e8a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af6761fb4da6e8a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af6761fb4da6e8a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af6761fb4da6e8a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af6761fb4da6e8a5)]
    fn reference_af6761fb4da6e8a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af6761fb4da6e8a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0193eb14d208323a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0193EB14D208323A,
        GROUP_NAME,
        "count_pcre_0_2_zii_build_0193eb14d208323a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0193eb14d208323a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0193eb14d208323a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0193eb14d208323a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0193eb14d208323a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0193eb14d208323a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0193eb14d208323a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0193eb14d208323a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0193eb14d208323a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0193eb14d208323a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0193eb14d208323a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0193eb14d208323a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0193eb14d208323a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0193eb14d208323a)]
    fn native_0193eb14d208323a(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0193eb14d208323a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0193eb14d208323a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0193EB14D208323A,
        GROUP_NAME,
        "count_rust_0_2_zii_build_0193eb14d208323a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0193eb14d208323a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0193eb14d208323a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0193eb14d208323a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0193eb14d208323a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0193eb14d208323a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0193eb14d208323a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0193eb14d208323a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0193eb14d208323a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0193eb14d208323a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0193eb14d208323a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0193eb14d208323a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0193eb14d208323a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0193eb14d208323a)]
    fn rust_0193eb14d208323a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0193eb14d208323a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0193eb14d208323a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0193EB14D208323A,
        GROUP_NAME,
        "count_rust_0_2_zii_build_0193eb14d208323a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0193eb14d208323a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0193eb14d208323a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0193eb14d208323a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0193eb14d208323a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0193eb14d208323a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0193eb14d208323a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0193eb14d208323a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0193eb14d208323a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0193eb14d208323a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0193eb14d208323a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0193eb14d208323a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0193eb14d208323a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0193eb14d208323a)]
    fn reference_0193eb14d208323a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0193eb14d208323a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_947411bb51ff9063(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_947411BB51FF9063,
        GROUP_NAME,
        "count_pcre_0_2_iball_1_947411bb51ff9063"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_947411bb51ff9063)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_947411bb51ff9063)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_947411bb51ff9063)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_947411bb51ff9063)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_947411bb51ff9063)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_947411bb51ff9063)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_947411bb51ff9063)]
    #[bench::zero_run(args = (7usize), setup = setup_native_947411bb51ff9063)]
    #[bench::space_run(args = (8usize), setup = setup_native_947411bb51ff9063)]
    #[bench::newline_run(args = (9usize), setup = setup_native_947411bb51ff9063)]
    #[bench::alternating(args = (10usize), setup = setup_native_947411bb51ff9063)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_947411bb51ff9063)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_947411bb51ff9063)]
    fn native_947411bb51ff9063(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_947411bb51ff9063"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_947411bb51ff9063(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_947411BB51FF9063,
        GROUP_NAME,
        "count_rust_0_2_iball_1_947411bb51ff9063"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_947411bb51ff9063)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_947411bb51ff9063)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_947411bb51ff9063)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_947411bb51ff9063)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_947411bb51ff9063)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_947411bb51ff9063)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_947411bb51ff9063)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_947411bb51ff9063)]
    #[bench::space_run(args = (8usize), setup = setup_rust_947411bb51ff9063)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_947411bb51ff9063)]
    #[bench::alternating(args = (10usize), setup = setup_rust_947411bb51ff9063)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_947411bb51ff9063)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_947411bb51ff9063)]
    fn rust_947411bb51ff9063(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_947411bb51ff9063"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_947411bb51ff9063(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_947411BB51FF9063,
        GROUP_NAME,
        "count_rust_0_2_iball_1_947411bb51ff9063"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_947411bb51ff9063)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_947411bb51ff9063)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_947411bb51ff9063)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_947411bb51ff9063)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_947411bb51ff9063)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_947411bb51ff9063)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_947411bb51ff9063)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_947411bb51ff9063)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_947411bb51ff9063)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_947411bb51ff9063)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_947411bb51ff9063)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_947411bb51ff9063)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_947411bb51ff9063)]
    fn reference_947411bb51ff9063(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_947411bb51ff9063"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0807fc53da66eb25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0807FC53DA66EB25,
        GROUP_NAME,
        "count_pcre_0_2_0_9_0807fc53da66eb25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0807fc53da66eb25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0807fc53da66eb25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0807fc53da66eb25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0807fc53da66eb25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0807fc53da66eb25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0807fc53da66eb25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0807fc53da66eb25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0807fc53da66eb25)]
    #[bench::space_run(args = (8usize), setup = setup_native_0807fc53da66eb25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0807fc53da66eb25)]
    #[bench::alternating(args = (10usize), setup = setup_native_0807fc53da66eb25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0807fc53da66eb25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0807fc53da66eb25)]
    fn native_0807fc53da66eb25(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0807fc53da66eb25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0807fc53da66eb25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0807FC53DA66EB25,
        GROUP_NAME,
        "count_rust_0_2_0_9_0807fc53da66eb25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0807fc53da66eb25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0807fc53da66eb25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0807fc53da66eb25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0807fc53da66eb25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0807fc53da66eb25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0807fc53da66eb25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0807fc53da66eb25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0807fc53da66eb25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0807fc53da66eb25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0807fc53da66eb25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0807fc53da66eb25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0807fc53da66eb25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0807fc53da66eb25)]
    fn rust_0807fc53da66eb25(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0807fc53da66eb25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0807fc53da66eb25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0807FC53DA66EB25,
        GROUP_NAME,
        "count_rust_0_2_0_9_0807fc53da66eb25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0807fc53da66eb25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0807fc53da66eb25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0807fc53da66eb25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0807fc53da66eb25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0807fc53da66eb25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0807fc53da66eb25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0807fc53da66eb25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0807fc53da66eb25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0807fc53da66eb25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0807fc53da66eb25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0807fc53da66eb25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0807fc53da66eb25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0807fc53da66eb25)]
    fn reference_0807fc53da66eb25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0807fc53da66eb25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de6a2b2db6c7c677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE6A2B2DB6C7C677,
        GROUP_NAME,
        "count_pcre_0_2_sky_im_de6a2b2db6c7c677"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de6a2b2db6c7c677)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de6a2b2db6c7c677)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de6a2b2db6c7c677)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de6a2b2db6c7c677)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de6a2b2db6c7c677)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de6a2b2db6c7c677)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de6a2b2db6c7c677)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de6a2b2db6c7c677)]
    #[bench::space_run(args = (8usize), setup = setup_native_de6a2b2db6c7c677)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de6a2b2db6c7c677)]
    #[bench::alternating(args = (10usize), setup = setup_native_de6a2b2db6c7c677)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de6a2b2db6c7c677)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de6a2b2db6c7c677)]
    fn native_de6a2b2db6c7c677(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de6a2b2db6c7c677"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de6a2b2db6c7c677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE6A2B2DB6C7C677,
        GROUP_NAME,
        "count_rust_0_2_sky_im_de6a2b2db6c7c677"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de6a2b2db6c7c677)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de6a2b2db6c7c677)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de6a2b2db6c7c677)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de6a2b2db6c7c677)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de6a2b2db6c7c677)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de6a2b2db6c7c677)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de6a2b2db6c7c677)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de6a2b2db6c7c677)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de6a2b2db6c7c677)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de6a2b2db6c7c677)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de6a2b2db6c7c677)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de6a2b2db6c7c677)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de6a2b2db6c7c677)]
    fn rust_de6a2b2db6c7c677(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de6a2b2db6c7c677"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de6a2b2db6c7c677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE6A2B2DB6C7C677,
        GROUP_NAME,
        "count_rust_0_2_sky_im_de6a2b2db6c7c677"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de6a2b2db6c7c677)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de6a2b2db6c7c677)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de6a2b2db6c7c677)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de6a2b2db6c7c677)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de6a2b2db6c7c677)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de6a2b2db6c7c677)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de6a2b2db6c7c677)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de6a2b2db6c7c677)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de6a2b2db6c7c677)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de6a2b2db6c7c677)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de6a2b2db6c7c677)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de6a2b2db6c7c677)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de6a2b2db6c7c677)]
    fn reference_de6a2b2db6c7c677(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de6a2b2db6c7c677"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c6de814529acaba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C6DE814529ACABA,
        GROUP_NAME,
        "count_pcre_0_2_samsung_samsung_1c6de814529acaba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c6de814529acaba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c6de814529acaba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c6de814529acaba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c6de814529acaba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c6de814529acaba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c6de814529acaba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c6de814529acaba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c6de814529acaba)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c6de814529acaba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c6de814529acaba)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c6de814529acaba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c6de814529acaba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c6de814529acaba)]
    fn native_1c6de814529acaba(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c6de814529acaba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c6de814529acaba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C6DE814529ACABA,
        GROUP_NAME,
        "count_rust_0_2_samsung_samsung_1c6de814529acaba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c6de814529acaba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c6de814529acaba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c6de814529acaba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c6de814529acaba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c6de814529acaba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c6de814529acaba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c6de814529acaba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c6de814529acaba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c6de814529acaba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c6de814529acaba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c6de814529acaba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c6de814529acaba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c6de814529acaba)]
    fn rust_1c6de814529acaba(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c6de814529acaba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c6de814529acaba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C6DE814529ACABA,
        GROUP_NAME,
        "count_rust_0_2_samsung_samsung_1c6de814529acaba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c6de814529acaba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c6de814529acaba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c6de814529acaba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c6de814529acaba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c6de814529acaba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c6de814529acaba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c6de814529acaba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c6de814529acaba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c6de814529acaba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c6de814529acaba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c6de814529acaba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c6de814529acaba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c6de814529acaba)]
    fn reference_1c6de814529acaba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c6de814529acaba"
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
                criterion::BenchmarkId::new(NATIVE_3D680BB8C2053A3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d680bb8c2053a3f(regime);
                    bencher.iter(|| native_3d680bb8c2053a3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D680BB8C2053A3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d680bb8c2053a3f(regime);
                    bencher.iter(|| rust_3d680bb8c2053a3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D680BB8C2053A3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d680bb8c2053a3f(regime);
                    bencher.iter(|| reference_3d680bb8c2053a3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4607A2AF159B04D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4607a2af159b04d6(regime);
                    bencher.iter(|| native_4607a2af159b04d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4607A2AF159B04D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4607a2af159b04d6(regime);
                    bencher.iter(|| rust_4607a2af159b04d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4607A2AF159B04D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4607a2af159b04d6(regime);
                    bencher.iter(|| reference_4607a2af159b04d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67ECA49EE519FD21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67eca49ee519fd21(regime);
                    bencher.iter(|| native_67eca49ee519fd21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67ECA49EE519FD21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67eca49ee519fd21(regime);
                    bencher.iter(|| rust_67eca49ee519fd21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67ECA49EE519FD21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67eca49ee519fd21(regime);
                    bencher.iter(|| reference_67eca49ee519fd21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69755810889AC91A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69755810889ac91a(regime);
                    bencher.iter(|| native_69755810889ac91a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69755810889AC91A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69755810889ac91a(regime);
                    bencher.iter(|| rust_69755810889ac91a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69755810889AC91A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69755810889ac91a(regime);
                    bencher.iter(|| reference_69755810889ac91a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DB80A0F3F7A5FE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6db80a0f3f7a5fe2(regime);
                    bencher.iter(|| native_6db80a0f3f7a5fe2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DB80A0F3F7A5FE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6db80a0f3f7a5fe2(regime);
                    bencher.iter(|| rust_6db80a0f3f7a5fe2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DB80A0F3F7A5FE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6db80a0f3f7a5fe2(regime);
                    bencher.iter(|| reference_6db80a0f3f7a5fe2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_719DC3F22799207B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_719dc3f22799207b(regime);
                    bencher.iter(|| native_719dc3f22799207b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_719DC3F22799207B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_719dc3f22799207b(regime);
                    bencher.iter(|| rust_719dc3f22799207b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_719DC3F22799207B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_719dc3f22799207b(regime);
                    bencher.iter(|| reference_719dc3f22799207b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83AD376DEDAE1447.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83ad376dedae1447(regime);
                    bencher.iter(|| native_83ad376dedae1447(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83AD376DEDAE1447.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83ad376dedae1447(regime);
                    bencher.iter(|| rust_83ad376dedae1447(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83AD376DEDAE1447.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83ad376dedae1447(regime);
                    bencher.iter(|| reference_83ad376dedae1447(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8340D8F5FF80164.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8340d8f5ff80164(regime);
                    bencher.iter(|| native_b8340d8f5ff80164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8340D8F5FF80164.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8340d8f5ff80164(regime);
                    bencher.iter(|| rust_b8340d8f5ff80164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8340D8F5FF80164.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8340d8f5ff80164(regime);
                    bencher.iter(|| reference_b8340d8f5ff80164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DEE195DC8A35686B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dee195dc8a35686b(regime);
                    bencher.iter(|| native_dee195dc8a35686b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEE195DC8A35686B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dee195dc8a35686b(regime);
                    bencher.iter(|| rust_dee195dc8a35686b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEE195DC8A35686B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dee195dc8a35686b(regime);
                    bencher.iter(|| reference_dee195dc8a35686b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3EE9AF1D93057EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3ee9af1d93057ec(regime);
                    bencher.iter(|| native_f3ee9af1d93057ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3EE9AF1D93057EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3ee9af1d93057ec(regime);
                    bencher.iter(|| rust_f3ee9af1d93057ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3EE9AF1D93057EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3ee9af1d93057ec(regime);
                    bencher.iter(|| reference_f3ee9af1d93057ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96C79852E7A56C33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96c79852e7a56c33(regime);
                    bencher.iter(|| native_96c79852e7a56c33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96C79852E7A56C33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96c79852e7a56c33(regime);
                    bencher.iter(|| rust_96c79852e7a56c33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96C79852E7A56C33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96c79852e7a56c33(regime);
                    bencher.iter(|| reference_96c79852e7a56c33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4760016A2E9CC379.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4760016a2e9cc379(regime);
                    bencher.iter(|| native_4760016a2e9cc379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4760016A2E9CC379.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4760016a2e9cc379(regime);
                    bencher.iter(|| rust_4760016a2e9cc379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4760016A2E9CC379.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4760016a2e9cc379(regime);
                    bencher.iter(|| reference_4760016a2e9cc379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D1F1E112F698175.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d1f1e112f698175(regime);
                    bencher.iter(|| native_5d1f1e112f698175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D1F1E112F698175.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d1f1e112f698175(regime);
                    bencher.iter(|| rust_5d1f1e112f698175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D1F1E112F698175.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d1f1e112f698175(regime);
                    bencher.iter(|| reference_5d1f1e112f698175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CB2282D1B2421A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cb2282d1b2421a9(regime);
                    bencher.iter(|| native_0cb2282d1b2421a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CB2282D1B2421A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cb2282d1b2421a9(regime);
                    bencher.iter(|| rust_0cb2282d1b2421a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CB2282D1B2421A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cb2282d1b2421a9(regime);
                    bencher.iter(|| reference_0cb2282d1b2421a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8418DF5C1577F845.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8418df5c1577f845(regime);
                    bencher.iter(|| native_8418df5c1577f845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8418DF5C1577F845.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8418df5c1577f845(regime);
                    bencher.iter(|| rust_8418df5c1577f845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8418DF5C1577F845.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8418df5c1577f845(regime);
                    bencher.iter(|| reference_8418df5c1577f845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA65686C1B43F7EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da65686c1b43f7ea(regime);
                    bencher.iter(|| native_da65686c1b43f7ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA65686C1B43F7EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da65686c1b43f7ea(regime);
                    bencher.iter(|| rust_da65686c1b43f7ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA65686C1B43F7EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da65686c1b43f7ea(regime);
                    bencher.iter(|| reference_da65686c1b43f7ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FEAA0D55EEAD250.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4feaa0d55eead250(regime);
                    bencher.iter(|| native_4feaa0d55eead250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FEAA0D55EEAD250.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4feaa0d55eead250(regime);
                    bencher.iter(|| rust_4feaa0d55eead250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FEAA0D55EEAD250.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4feaa0d55eead250(regime);
                    bencher.iter(|| reference_4feaa0d55eead250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70324D38861C9275.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70324d38861c9275(regime);
                    bencher.iter(|| native_70324d38861c9275(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70324D38861C9275.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70324d38861c9275(regime);
                    bencher.iter(|| rust_70324d38861c9275(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70324D38861C9275.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70324d38861c9275(regime);
                    bencher.iter(|| reference_70324d38861c9275(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A01D70DE87785DF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a01d70de87785df7(regime);
                    bencher.iter(|| native_a01d70de87785df7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A01D70DE87785DF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a01d70de87785df7(regime);
                    bencher.iter(|| rust_a01d70de87785df7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A01D70DE87785DF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a01d70de87785df7(regime);
                    bencher.iter(|| reference_a01d70de87785df7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC28650B8F13DFAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc28650b8f13dfad(regime);
                    bencher.iter(|| native_cc28650b8f13dfad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC28650B8F13DFAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc28650b8f13dfad(regime);
                    bencher.iter(|| rust_cc28650b8f13dfad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC28650B8F13DFAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc28650b8f13dfad(regime);
                    bencher.iter(|| reference_cc28650b8f13dfad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_653C3280EA49040D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_653c3280ea49040d(regime);
                    bencher.iter(|| native_653c3280ea49040d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_653C3280EA49040D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_653c3280ea49040d(regime);
                    bencher.iter(|| rust_653c3280ea49040d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_653C3280EA49040D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_653c3280ea49040d(regime);
                    bencher.iter(|| reference_653c3280ea49040d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A4524A076F1665C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a4524a076f1665c5(regime);
                    bencher.iter(|| native_a4524a076f1665c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4524A076F1665C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4524a076f1665c5(regime);
                    bencher.iter(|| rust_a4524a076f1665c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4524A076F1665C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4524a076f1665c5(regime);
                    bencher.iter(|| reference_a4524a076f1665c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C0DDDF19E6F2C10B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c0dddf19e6f2c10b(regime);
                    bencher.iter(|| native_c0dddf19e6f2c10b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0DDDF19E6F2C10B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0dddf19e6f2c10b(regime);
                    bencher.iter(|| rust_c0dddf19e6f2c10b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0DDDF19E6F2C10B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0dddf19e6f2c10b(regime);
                    bencher.iter(|| reference_c0dddf19e6f2c10b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_470121990CE51F52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_470121990ce51f52(regime);
                    bencher.iter(|| native_470121990ce51f52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_470121990CE51F52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_470121990ce51f52(regime);
                    bencher.iter(|| rust_470121990ce51f52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_470121990CE51F52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_470121990ce51f52(regime);
                    bencher.iter(|| reference_470121990ce51f52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4800FAD0E2635B09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4800fad0e2635b09(regime);
                    bencher.iter(|| native_4800fad0e2635b09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4800FAD0E2635B09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4800fad0e2635b09(regime);
                    bencher.iter(|| rust_4800fad0e2635b09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4800FAD0E2635B09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4800fad0e2635b09(regime);
                    bencher.iter(|| reference_4800fad0e2635b09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C978812BC0203B15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c978812bc0203b15(regime);
                    bencher.iter(|| native_c978812bc0203b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C978812BC0203B15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c978812bc0203b15(regime);
                    bencher.iter(|| rust_c978812bc0203b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C978812BC0203B15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c978812bc0203b15(regime);
                    bencher.iter(|| reference_c978812bc0203b15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF6761FB4DA6E8A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af6761fb4da6e8a5(regime);
                    bencher.iter(|| native_af6761fb4da6e8a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF6761FB4DA6E8A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af6761fb4da6e8a5(regime);
                    bencher.iter(|| rust_af6761fb4da6e8a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF6761FB4DA6E8A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af6761fb4da6e8a5(regime);
                    bencher.iter(|| reference_af6761fb4da6e8a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0193EB14D208323A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0193eb14d208323a(regime);
                    bencher.iter(|| native_0193eb14d208323a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0193EB14D208323A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0193eb14d208323a(regime);
                    bencher.iter(|| rust_0193eb14d208323a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0193EB14D208323A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0193eb14d208323a(regime);
                    bencher.iter(|| reference_0193eb14d208323a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_947411BB51FF9063.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_947411bb51ff9063(regime);
                    bencher.iter(|| native_947411bb51ff9063(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_947411BB51FF9063.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_947411bb51ff9063(regime);
                    bencher.iter(|| rust_947411bb51ff9063(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_947411BB51FF9063.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_947411bb51ff9063(regime);
                    bencher.iter(|| reference_947411bb51ff9063(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0807FC53DA66EB25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0807fc53da66eb25(regime);
                    bencher.iter(|| native_0807fc53da66eb25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0807FC53DA66EB25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0807fc53da66eb25(regime);
                    bencher.iter(|| rust_0807fc53da66eb25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0807FC53DA66EB25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0807fc53da66eb25(regime);
                    bencher.iter(|| reference_0807fc53da66eb25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE6A2B2DB6C7C677.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de6a2b2db6c7c677(regime);
                    bencher.iter(|| native_de6a2b2db6c7c677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE6A2B2DB6C7C677.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de6a2b2db6c7c677(regime);
                    bencher.iter(|| rust_de6a2b2db6c7c677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE6A2B2DB6C7C677.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de6a2b2db6c7c677(regime);
                    bencher.iter(|| reference_de6a2b2db6c7c677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C6DE814529ACABA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c6de814529acaba(regime);
                    bencher.iter(|| native_1c6de814529acaba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C6DE814529ACABA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c6de814529acaba(regime);
                    bencher.iter(|| rust_1c6de814529acaba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C6DE814529ACABA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c6de814529acaba(regime);
                    bencher.iter(|| reference_1c6de814529acaba(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_3D680BB8C2053A3F , RUST_3D680BB8C2053A3F , REFERENCE_3D680BB8C2053A3F , NATIVE_4607A2AF159B04D6 , RUST_4607A2AF159B04D6 , REFERENCE_4607A2AF159B04D6 , NATIVE_67ECA49EE519FD21 , RUST_67ECA49EE519FD21 , REFERENCE_67ECA49EE519FD21 , NATIVE_69755810889AC91A , RUST_69755810889AC91A , REFERENCE_69755810889AC91A , NATIVE_6DB80A0F3F7A5FE2 , RUST_6DB80A0F3F7A5FE2 , REFERENCE_6DB80A0F3F7A5FE2 , NATIVE_719DC3F22799207B , RUST_719DC3F22799207B , REFERENCE_719DC3F22799207B , NATIVE_83AD376DEDAE1447 , RUST_83AD376DEDAE1447 , REFERENCE_83AD376DEDAE1447 , NATIVE_B8340D8F5FF80164 , RUST_B8340D8F5FF80164 , REFERENCE_B8340D8F5FF80164 , NATIVE_DEE195DC8A35686B , RUST_DEE195DC8A35686B , REFERENCE_DEE195DC8A35686B , NATIVE_F3EE9AF1D93057EC , RUST_F3EE9AF1D93057EC , REFERENCE_F3EE9AF1D93057EC , NATIVE_96C79852E7A56C33 , RUST_96C79852E7A56C33 , REFERENCE_96C79852E7A56C33 , NATIVE_4760016A2E9CC379 , RUST_4760016A2E9CC379 , REFERENCE_4760016A2E9CC379 , NATIVE_5D1F1E112F698175 , RUST_5D1F1E112F698175 , REFERENCE_5D1F1E112F698175 , NATIVE_0CB2282D1B2421A9 , RUST_0CB2282D1B2421A9 , REFERENCE_0CB2282D1B2421A9 , NATIVE_8418DF5C1577F845 , RUST_8418DF5C1577F845 , REFERENCE_8418DF5C1577F845 , NATIVE_DA65686C1B43F7EA , RUST_DA65686C1B43F7EA , REFERENCE_DA65686C1B43F7EA , NATIVE_4FEAA0D55EEAD250 , RUST_4FEAA0D55EEAD250 , REFERENCE_4FEAA0D55EEAD250 , NATIVE_70324D38861C9275 , RUST_70324D38861C9275 , REFERENCE_70324D38861C9275 , NATIVE_A01D70DE87785DF7 , RUST_A01D70DE87785DF7 , REFERENCE_A01D70DE87785DF7 , NATIVE_CC28650B8F13DFAD , RUST_CC28650B8F13DFAD , REFERENCE_CC28650B8F13DFAD , NATIVE_653C3280EA49040D , RUST_653C3280EA49040D , REFERENCE_653C3280EA49040D , NATIVE_A4524A076F1665C5 , RUST_A4524A076F1665C5 , REFERENCE_A4524A076F1665C5 , NATIVE_C0DDDF19E6F2C10B , RUST_C0DDDF19E6F2C10B , REFERENCE_C0DDDF19E6F2C10B , NATIVE_470121990CE51F52 , RUST_470121990CE51F52 , REFERENCE_470121990CE51F52 , NATIVE_4800FAD0E2635B09 , RUST_4800FAD0E2635B09 , REFERENCE_4800FAD0E2635B09 , NATIVE_C978812BC0203B15 , RUST_C978812BC0203B15 , REFERENCE_C978812BC0203B15 , NATIVE_AF6761FB4DA6E8A5 , RUST_AF6761FB4DA6E8A5 , REFERENCE_AF6761FB4DA6E8A5 , NATIVE_0193EB14D208323A , RUST_0193EB14D208323A , REFERENCE_0193EB14D208323A , NATIVE_947411BB51FF9063 , RUST_947411BB51FF9063 , REFERENCE_947411BB51FF9063 , NATIVE_0807FC53DA66EB25 , RUST_0807FC53DA66EB25 , REFERENCE_0807FC53DA66EB25 , NATIVE_DE6A2B2DB6C7C677 , RUST_DE6A2B2DB6C7C677 , REFERENCE_DE6A2B2DB6C7C677 , NATIVE_1C6DE814529ACABA , RUST_1C6DE814529ACABA , REFERENCE_1C6DE814529ACABA] , } , } ,);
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
