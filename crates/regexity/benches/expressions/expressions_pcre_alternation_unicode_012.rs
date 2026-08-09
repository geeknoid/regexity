//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_012";
regexity::regex!(
    Native0,
    "; {0,2}(TREQ[ _\\-])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "; {0,2}(TREQ[ _\\-])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "; {0,2}(T\\-0[12][^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "; {0,2}(T\\-0[12][^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}(SPX[_\\-]\\d[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}(SPX[_\\-]\\d[^;/]*)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "; {0,2}(Q[Mm]obile)_([^_]+)_([^_]+?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "; {0,2}(Q[Mm]obile)_([^_]+)_([^_]+?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "; {0,2}(TA[CD]-\\d+[^;/]{0,100})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "; {0,2}(TA[CD]-\\d+[^;/]{0,100})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "; {0,2}(imx5[13]_[^/]{1,50})(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "; {0,2}(imx5[13]_[^/]{1,50})(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "; {0,2}(T[BM]-\\d{3}[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "; {0,2}(T[BM]-\\d{3}[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "; {0,2}(A\\d+)[ _](Duo|)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "; {0,2}(A\\d+)[ _](Duo|)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "; {0,2}(MFC\\d+)[A-Z]{2}([^;,/]*),?(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "; {0,2}(MFC\\d+)[A-Z]{2}([^;,/]*),?(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "; {0,2}(SmartTab\\d+)[^;]{0,50}(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "; {0,2}(SmartTab\\d+)[^;]{0,50}(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; {0,2}(RK\\d+),?(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "; {0,2}(RK\\d+),?(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "; {0,2}(Glass \\d+)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "; {0,2}(Glass \\d+)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "; {0,2}(AX5\\d+)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "; {0,2}(AX5\\d+)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "; {0,2}(TP-\\d+)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "; {0,2}(TP-\\d+)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "; {0,2}(N-\\d+[CDE])(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "; {0,2}(N-\\d+[CDE])(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "; {0,2}(TM-SM\\d+[^;/]{1,50}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "; {0,2}(TM-SM\\d+[^;/]{1,50}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "; {0,2}(SN\\d+T[^;\\)/]*)(?: Build|[;\\)])",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "; {0,2}(SN\\d+T[^;\\)/]*)(?: Build|[;\\)])",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "; {0,2}(TP\\d+(?:\\.\\d+|)\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "; {0,2}(TP\\d+(?:\\.\\d+|)\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "; {0,2}(INFOBAR [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "; {0,2}(INFOBAR [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "; {0,2}(MOB-[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "; {0,2}(MOB-[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "; {0,2}(Dslide [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "; {0,2}(Dslide [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "; {0,2}(Maxwell [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "; {0,2}(Maxwell [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}(OnePAD[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; {0,2}(OnePAD[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "; {0,2}(andromax[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "; {0,2}(andromax[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "; {0,2}(Xperia [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "; {0,2}(Xperia [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "; {0,2}(AT-AS[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "; {0,2}(AT-AS[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}(MOMO[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}(MOMO[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}(IMAGINE [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}(IMAGINE [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "; {0,2}(tolino [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "; {0,2}(tolino [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "; {0,2}(PAD-FMD[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "; {0,2}(PAD-FMD[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "; {0,2}((?:SC)\\-[A-Za-z0-9 ]{1,50})(/?[^ ]*|)\\)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "; {0,2}((?:SC)\\-[A-Za-z0-9 ]{1,50})(/?[^ ]*|)\\)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "; {0,2}(PLT[0-9]{4}.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "; {0,2}(PLT[0-9]{4}.{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4096usize,
        id: "ee8b988e7a351ece",
        pattern: "; {0,2}(TREQ[ _\\-])([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4098usize,
        id: "518adfed2b0801b3",
        pattern: "; {0,2}(T\\-0[12][^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4061usize,
        id: "fb92cd297a9aea59",
        pattern: "; {0,2}(SPX[_\\-]\\d[^;/]*)(?: Build|\\) AppleWebKit)",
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
        index: 4040usize,
        id: "ff30907decd62c9b",
        pattern: "; {0,2}(Q[Mm]obile)_([^_]+)_([^_]+?)(?: Build|\\) AppleWebKit)",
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
        index: 4084usize,
        id: "e6517dd061dda0a9",
        pattern: "; {0,2}(TA[CD]-\\d+[^;/]{0,100})(?: Build|\\) AppleWebKit)",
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
        index: 4140usize,
        id: "a3022270d5b6fe91",
        pattern: "; {0,2}(imx5[13]_[^/]{1,50})(?: Build|\\) AppleWebKit)",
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
        index: 4097usize,
        id: "25ad0826bb65bebe",
        pattern: "; {0,2}(T[BM]-\\d{3}[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3888usize,
        id: "3f79d400bc25dee2",
        pattern: "; {0,2}(A\\d+)[ _](Duo|)(?: Build|\\) AppleWebKit)",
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
        index: 3995usize,
        id: "9f2cbf30496e2077",
        pattern: "; {0,2}(MFC\\d+)[A-Z]{2}([^;,/]*),?(?: Build|\\) AppleWebKit)",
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
        index: 4067usize,
        id: "a7b34d821384a935",
        pattern: "; {0,2}(SmartTab\\d+)[^;]{0,50}(?: Build|\\) AppleWebKit)",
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
        index: 4044usize,
        id: "527b5576ab0d1f6d",
        pattern: "; {0,2}(RK\\d+),?(?: Build|\\) AppleWebKit)",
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
        index: 3938usize,
        id: "81fbef056a3a2e23",
        pattern: "; {0,2}(Glass \\d+)(?: Build|\\) AppleWebKit)",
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
        index: 3887usize,
        id: "b08800ccbba44c83",
        pattern: "; {0,2}(AX5\\d+)(?: Build|\\) AppleWebKit)",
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
        index: 4092usize,
        id: "d0a4dd6f9b0c1326",
        pattern: "; {0,2}(TP-\\d+)(?: Build|\\) AppleWebKit)",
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
        index: 4015usize,
        id: "662a52f9cf50abbc",
        pattern: "; {0,2}(N-\\d+[CDE])(?: Build|\\) AppleWebKit)",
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
        index: 4090usize,
        id: "450b13a7131a9592",
        pattern: "; {0,2}(TM-SM\\d+[^;/]{1,50}?)(?: Build|\\) AppleWebKit)",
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
        index: 4059usize,
        id: "c10120eb22236724",
        pattern: "; {0,2}(SN\\d+T[^;\\)/]*)(?: Build|[;\\)])",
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
        index: 4095usize,
        id: "d65059ac96074090",
        pattern: "; {0,2}(TP\\d+(?:\\.\\d+|)\\-\\d[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3951usize,
        id: "04ad7664f1d39d66",
        pattern: "; {0,2}(INFOBAR [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3999usize,
        id: "347f742b19abb714",
        pattern: "; {0,2}(MOB-[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3915usize,
        id: "72c35341c98fc67a",
        pattern: "; {0,2}(Dslide [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4006usize,
        id: "78bbc7c2fc7093ed",
        pattern: "; {0,2}(Maxwell [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4025usize,
        id: "9c5b250bdbef0974",
        pattern: "; {0,2}(OnePAD[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4134usize,
        id: "b2eab032a0f44dff",
        pattern: "; {0,2}(andromax[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4110usize,
        id: "bc798397f330e892",
        pattern: "; {0,2}(Xperia [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3885usize,
        id: "be326501b61cf0ef",
        pattern: "; {0,2}(AT-AS[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4002usize,
        id: "c53e28f8ea3361e7",
        pattern: "; {0,2}(MOMO[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3949usize,
        id: "c73eb8373b3f3a5f",
        pattern: "; {0,2}(IMAGINE [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4147usize,
        id: "e3f6bcebf3bc5e92",
        pattern: "; {0,2}(tolino [^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 4031usize,
        id: "f693409b2884645a",
        pattern: "; {0,2}(PAD-FMD[^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3793usize,
        id: "4cdb147a093ebe86",
        pattern: "; {0,2}((?:SC)\\-[A-Za-z0-9 ]{1,50})(/?[^ ]*|)\\)",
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
        index: 4034usize,
        id: "c6614d6d38a37dd3",
        pattern: "; {0,2}(PLT[0-9]{4}.{0,200}?)(?: Build|\\) AppleWebKit)",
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
    fn setup_native_ee8b988e7a351ece(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE8B988E7A351ECE,
        GROUP_NAME,
        "count_pcre_0_2_treq_1_ee8b988e7a351ece"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee8b988e7a351ece)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee8b988e7a351ece)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee8b988e7a351ece)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee8b988e7a351ece)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee8b988e7a351ece)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee8b988e7a351ece)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee8b988e7a351ece)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee8b988e7a351ece)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee8b988e7a351ece)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee8b988e7a351ece)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee8b988e7a351ece)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee8b988e7a351ece)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee8b988e7a351ece)]
    fn native_ee8b988e7a351ece(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee8b988e7a351ece"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee8b988e7a351ece(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE8B988E7A351ECE,
        GROUP_NAME,
        "count_rust_0_2_treq_1_ee8b988e7a351ece"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee8b988e7a351ece)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee8b988e7a351ece)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee8b988e7a351ece)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee8b988e7a351ece)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee8b988e7a351ece)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee8b988e7a351ece)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee8b988e7a351ece)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee8b988e7a351ece)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee8b988e7a351ece)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee8b988e7a351ece)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee8b988e7a351ece)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee8b988e7a351ece)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee8b988e7a351ece)]
    fn rust_ee8b988e7a351ece(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee8b988e7a351ece"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee8b988e7a351ece(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE8B988E7A351ECE,
        GROUP_NAME,
        "count_rust_0_2_treq_1_ee8b988e7a351ece"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee8b988e7a351ece)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee8b988e7a351ece)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee8b988e7a351ece)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee8b988e7a351ece)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee8b988e7a351ece)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee8b988e7a351ece)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee8b988e7a351ece)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee8b988e7a351ece)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee8b988e7a351ece)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee8b988e7a351ece)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee8b988e7a351ece)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee8b988e7a351ece)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee8b988e7a351ece)]
    fn reference_ee8b988e7a351ece(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee8b988e7a351ece"
        );
        std::hint::black_box(result)
    }
    fn setup_native_518adfed2b0801b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_518ADFED2B0801B3,
        GROUP_NAME,
        "count_pcre_0_2_t_0_518adfed2b0801b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_518adfed2b0801b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_518adfed2b0801b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_518adfed2b0801b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_518adfed2b0801b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_518adfed2b0801b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_518adfed2b0801b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_518adfed2b0801b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_518adfed2b0801b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_518adfed2b0801b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_518adfed2b0801b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_518adfed2b0801b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_518adfed2b0801b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_518adfed2b0801b3)]
    fn native_518adfed2b0801b3(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_518adfed2b0801b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_518adfed2b0801b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_518ADFED2B0801B3,
        GROUP_NAME,
        "count_rust_0_2_t_0_518adfed2b0801b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_518adfed2b0801b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_518adfed2b0801b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_518adfed2b0801b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_518adfed2b0801b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_518adfed2b0801b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_518adfed2b0801b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_518adfed2b0801b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_518adfed2b0801b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_518adfed2b0801b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_518adfed2b0801b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_518adfed2b0801b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_518adfed2b0801b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_518adfed2b0801b3)]
    fn rust_518adfed2b0801b3(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_518adfed2b0801b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_518adfed2b0801b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_518ADFED2B0801B3,
        GROUP_NAME,
        "count_rust_0_2_t_0_518adfed2b0801b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_518adfed2b0801b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_518adfed2b0801b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_518adfed2b0801b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_518adfed2b0801b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_518adfed2b0801b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_518adfed2b0801b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_518adfed2b0801b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_518adfed2b0801b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_518adfed2b0801b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_518adfed2b0801b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_518adfed2b0801b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_518adfed2b0801b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_518adfed2b0801b3)]
    fn reference_518adfed2b0801b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_518adfed2b0801b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb92cd297a9aea59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB92CD297A9AEA59,
        GROUP_NAME,
        "count_pcre_0_2_spx_d_fb92cd297a9aea59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb92cd297a9aea59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb92cd297a9aea59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb92cd297a9aea59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb92cd297a9aea59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb92cd297a9aea59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb92cd297a9aea59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb92cd297a9aea59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb92cd297a9aea59)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb92cd297a9aea59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb92cd297a9aea59)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb92cd297a9aea59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb92cd297a9aea59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb92cd297a9aea59)]
    fn native_fb92cd297a9aea59(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb92cd297a9aea59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb92cd297a9aea59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB92CD297A9AEA59,
        GROUP_NAME,
        "count_rust_0_2_spx_d_fb92cd297a9aea59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb92cd297a9aea59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb92cd297a9aea59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb92cd297a9aea59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb92cd297a9aea59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb92cd297a9aea59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb92cd297a9aea59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb92cd297a9aea59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb92cd297a9aea59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb92cd297a9aea59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb92cd297a9aea59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb92cd297a9aea59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb92cd297a9aea59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb92cd297a9aea59)]
    fn rust_fb92cd297a9aea59(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb92cd297a9aea59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb92cd297a9aea59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB92CD297A9AEA59,
        GROUP_NAME,
        "count_rust_0_2_spx_d_fb92cd297a9aea59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb92cd297a9aea59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb92cd297a9aea59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb92cd297a9aea59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb92cd297a9aea59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb92cd297a9aea59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb92cd297a9aea59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb92cd297a9aea59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb92cd297a9aea59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb92cd297a9aea59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb92cd297a9aea59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb92cd297a9aea59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb92cd297a9aea59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb92cd297a9aea59)]
    fn reference_fb92cd297a9aea59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb92cd297a9aea59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff30907decd62c9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF30907DECD62C9B,
        GROUP_NAME,
        "count_pcre_0_2_q_mm_ff30907decd62c9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff30907decd62c9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff30907decd62c9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff30907decd62c9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff30907decd62c9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff30907decd62c9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff30907decd62c9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff30907decd62c9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff30907decd62c9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff30907decd62c9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff30907decd62c9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff30907decd62c9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff30907decd62c9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff30907decd62c9b)]
    fn native_ff30907decd62c9b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff30907decd62c9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff30907decd62c9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF30907DECD62C9B,
        GROUP_NAME,
        "count_rust_0_2_q_mm_ff30907decd62c9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff30907decd62c9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff30907decd62c9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff30907decd62c9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff30907decd62c9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff30907decd62c9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff30907decd62c9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff30907decd62c9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff30907decd62c9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff30907decd62c9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff30907decd62c9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff30907decd62c9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff30907decd62c9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff30907decd62c9b)]
    fn rust_ff30907decd62c9b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff30907decd62c9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff30907decd62c9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF30907DECD62C9B,
        GROUP_NAME,
        "count_rust_0_2_q_mm_ff30907decd62c9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff30907decd62c9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff30907decd62c9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff30907decd62c9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff30907decd62c9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff30907decd62c9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff30907decd62c9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff30907decd62c9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff30907decd62c9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff30907decd62c9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff30907decd62c9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff30907decd62c9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff30907decd62c9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff30907decd62c9b)]
    fn reference_ff30907decd62c9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff30907decd62c9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6517dd061dda0a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6517DD061DDA0A9,
        GROUP_NAME,
        "count_pcre_0_2_ta_cd_e6517dd061dda0a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6517dd061dda0a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6517dd061dda0a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6517dd061dda0a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6517dd061dda0a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6517dd061dda0a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6517dd061dda0a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6517dd061dda0a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6517dd061dda0a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6517dd061dda0a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6517dd061dda0a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6517dd061dda0a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6517dd061dda0a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6517dd061dda0a9)]
    fn native_e6517dd061dda0a9(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6517dd061dda0a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6517dd061dda0a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6517DD061DDA0A9,
        GROUP_NAME,
        "count_rust_0_2_ta_cd_e6517dd061dda0a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6517dd061dda0a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6517dd061dda0a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6517dd061dda0a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6517dd061dda0a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6517dd061dda0a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6517dd061dda0a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6517dd061dda0a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6517dd061dda0a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6517dd061dda0a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6517dd061dda0a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6517dd061dda0a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6517dd061dda0a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6517dd061dda0a9)]
    fn rust_e6517dd061dda0a9(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6517dd061dda0a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6517dd061dda0a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6517DD061DDA0A9,
        GROUP_NAME,
        "count_rust_0_2_ta_cd_e6517dd061dda0a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6517dd061dda0a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6517dd061dda0a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6517dd061dda0a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6517dd061dda0a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6517dd061dda0a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6517dd061dda0a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6517dd061dda0a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6517dd061dda0a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6517dd061dda0a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6517dd061dda0a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6517dd061dda0a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6517dd061dda0a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6517dd061dda0a9)]
    fn reference_e6517dd061dda0a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6517dd061dda0a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3022270d5b6fe91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3022270D5B6FE91,
        GROUP_NAME,
        "count_pcre_0_2_imx5_13_a3022270d5b6fe91"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3022270d5b6fe91)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3022270d5b6fe91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3022270d5b6fe91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3022270d5b6fe91)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3022270d5b6fe91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3022270d5b6fe91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3022270d5b6fe91)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3022270d5b6fe91)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3022270d5b6fe91)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3022270d5b6fe91)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3022270d5b6fe91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3022270d5b6fe91)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3022270d5b6fe91)]
    fn native_a3022270d5b6fe91(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3022270d5b6fe91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3022270d5b6fe91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3022270D5B6FE91,
        GROUP_NAME,
        "count_rust_0_2_imx5_13_a3022270d5b6fe91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3022270d5b6fe91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3022270d5b6fe91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3022270d5b6fe91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3022270d5b6fe91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3022270d5b6fe91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3022270d5b6fe91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3022270d5b6fe91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3022270d5b6fe91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3022270d5b6fe91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3022270d5b6fe91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3022270d5b6fe91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3022270d5b6fe91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3022270d5b6fe91)]
    fn rust_a3022270d5b6fe91(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3022270d5b6fe91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3022270d5b6fe91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3022270D5B6FE91,
        GROUP_NAME,
        "count_rust_0_2_imx5_13_a3022270d5b6fe91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3022270d5b6fe91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3022270d5b6fe91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3022270d5b6fe91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3022270d5b6fe91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3022270d5b6fe91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3022270d5b6fe91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3022270d5b6fe91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3022270d5b6fe91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3022270d5b6fe91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3022270d5b6fe91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3022270d5b6fe91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3022270d5b6fe91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3022270d5b6fe91)]
    fn reference_a3022270d5b6fe91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3022270d5b6fe91"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25ad0826bb65bebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25AD0826BB65BEBE,
        GROUP_NAME,
        "count_pcre_0_2_t_bm_25ad0826bb65bebe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25ad0826bb65bebe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25ad0826bb65bebe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25ad0826bb65bebe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25ad0826bb65bebe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25ad0826bb65bebe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25ad0826bb65bebe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25ad0826bb65bebe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25ad0826bb65bebe)]
    #[bench::space_run(args = (8usize), setup = setup_native_25ad0826bb65bebe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25ad0826bb65bebe)]
    #[bench::alternating(args = (10usize), setup = setup_native_25ad0826bb65bebe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25ad0826bb65bebe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25ad0826bb65bebe)]
    fn native_25ad0826bb65bebe(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25ad0826bb65bebe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25ad0826bb65bebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25AD0826BB65BEBE,
        GROUP_NAME,
        "count_rust_0_2_t_bm_25ad0826bb65bebe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25ad0826bb65bebe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25ad0826bb65bebe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25ad0826bb65bebe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25ad0826bb65bebe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25ad0826bb65bebe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25ad0826bb65bebe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25ad0826bb65bebe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25ad0826bb65bebe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25ad0826bb65bebe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25ad0826bb65bebe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25ad0826bb65bebe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25ad0826bb65bebe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25ad0826bb65bebe)]
    fn rust_25ad0826bb65bebe(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25ad0826bb65bebe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25ad0826bb65bebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25AD0826BB65BEBE,
        GROUP_NAME,
        "count_rust_0_2_t_bm_25ad0826bb65bebe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25ad0826bb65bebe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25ad0826bb65bebe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25ad0826bb65bebe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25ad0826bb65bebe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25ad0826bb65bebe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25ad0826bb65bebe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25ad0826bb65bebe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25ad0826bb65bebe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25ad0826bb65bebe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25ad0826bb65bebe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25ad0826bb65bebe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25ad0826bb65bebe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25ad0826bb65bebe)]
    fn reference_25ad0826bb65bebe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25ad0826bb65bebe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f79d400bc25dee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F79D400BC25DEE2,
        GROUP_NAME,
        "count_pcre_0_2_a_d_3f79d400bc25dee2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f79d400bc25dee2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f79d400bc25dee2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f79d400bc25dee2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f79d400bc25dee2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f79d400bc25dee2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f79d400bc25dee2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f79d400bc25dee2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f79d400bc25dee2)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f79d400bc25dee2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f79d400bc25dee2)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f79d400bc25dee2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f79d400bc25dee2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f79d400bc25dee2)]
    fn native_3f79d400bc25dee2(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f79d400bc25dee2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f79d400bc25dee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F79D400BC25DEE2,
        GROUP_NAME,
        "count_rust_0_2_a_d_3f79d400bc25dee2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f79d400bc25dee2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f79d400bc25dee2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f79d400bc25dee2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f79d400bc25dee2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f79d400bc25dee2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f79d400bc25dee2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f79d400bc25dee2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f79d400bc25dee2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f79d400bc25dee2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f79d400bc25dee2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f79d400bc25dee2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f79d400bc25dee2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f79d400bc25dee2)]
    fn rust_3f79d400bc25dee2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f79d400bc25dee2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f79d400bc25dee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F79D400BC25DEE2,
        GROUP_NAME,
        "count_rust_0_2_a_d_3f79d400bc25dee2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f79d400bc25dee2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f79d400bc25dee2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f79d400bc25dee2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f79d400bc25dee2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f79d400bc25dee2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f79d400bc25dee2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f79d400bc25dee2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f79d400bc25dee2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f79d400bc25dee2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f79d400bc25dee2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f79d400bc25dee2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f79d400bc25dee2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f79d400bc25dee2)]
    fn reference_3f79d400bc25dee2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f79d400bc25dee2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9f2cbf30496e2077(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9F2CBF30496E2077,
        GROUP_NAME,
        "count_pcre_0_2_mfc_d_9f2cbf30496e2077"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9f2cbf30496e2077)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f2cbf30496e2077)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f2cbf30496e2077)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f2cbf30496e2077)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f2cbf30496e2077)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f2cbf30496e2077)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f2cbf30496e2077)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f2cbf30496e2077)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f2cbf30496e2077)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f2cbf30496e2077)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f2cbf30496e2077)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f2cbf30496e2077)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f2cbf30496e2077)]
    fn native_9f2cbf30496e2077(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f2cbf30496e2077"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f2cbf30496e2077(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F2CBF30496E2077,
        GROUP_NAME,
        "count_rust_0_2_mfc_d_9f2cbf30496e2077"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f2cbf30496e2077)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f2cbf30496e2077)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f2cbf30496e2077)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f2cbf30496e2077)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f2cbf30496e2077)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f2cbf30496e2077)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f2cbf30496e2077)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f2cbf30496e2077)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f2cbf30496e2077)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f2cbf30496e2077)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f2cbf30496e2077)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f2cbf30496e2077)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f2cbf30496e2077)]
    fn rust_9f2cbf30496e2077(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f2cbf30496e2077"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f2cbf30496e2077(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F2CBF30496E2077,
        GROUP_NAME,
        "count_rust_0_2_mfc_d_9f2cbf30496e2077"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f2cbf30496e2077)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f2cbf30496e2077)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f2cbf30496e2077)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f2cbf30496e2077)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f2cbf30496e2077)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f2cbf30496e2077)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f2cbf30496e2077)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f2cbf30496e2077)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f2cbf30496e2077)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f2cbf30496e2077)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f2cbf30496e2077)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f2cbf30496e2077)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f2cbf30496e2077)]
    fn reference_9f2cbf30496e2077(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f2cbf30496e2077"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7b34d821384a935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7B34D821384A935,
        GROUP_NAME,
        "count_pcre_0_2_smarttab_d_a7b34d821384a935"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7b34d821384a935)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7b34d821384a935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7b34d821384a935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7b34d821384a935)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7b34d821384a935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7b34d821384a935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7b34d821384a935)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7b34d821384a935)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7b34d821384a935)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7b34d821384a935)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7b34d821384a935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7b34d821384a935)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7b34d821384a935)]
    fn native_a7b34d821384a935(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7b34d821384a935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7b34d821384a935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7B34D821384A935,
        GROUP_NAME,
        "count_rust_0_2_smarttab_d_a7b34d821384a935"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7b34d821384a935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7b34d821384a935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7b34d821384a935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7b34d821384a935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7b34d821384a935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7b34d821384a935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7b34d821384a935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7b34d821384a935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7b34d821384a935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7b34d821384a935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7b34d821384a935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7b34d821384a935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7b34d821384a935)]
    fn rust_a7b34d821384a935(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7b34d821384a935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7b34d821384a935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7B34D821384A935,
        GROUP_NAME,
        "count_rust_0_2_smarttab_d_a7b34d821384a935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7b34d821384a935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7b34d821384a935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7b34d821384a935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7b34d821384a935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7b34d821384a935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7b34d821384a935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7b34d821384a935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7b34d821384a935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7b34d821384a935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7b34d821384a935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7b34d821384a935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7b34d821384a935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7b34d821384a935)]
    fn reference_a7b34d821384a935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7b34d821384a935"
        );
        std::hint::black_box(result)
    }
    fn setup_native_527b5576ab0d1f6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_527B5576AB0D1F6D,
        GROUP_NAME,
        "count_pcre_0_2_rk_d_527b5576ab0d1f6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_527b5576ab0d1f6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_527b5576ab0d1f6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_527b5576ab0d1f6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_527b5576ab0d1f6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_527b5576ab0d1f6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_527b5576ab0d1f6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_527b5576ab0d1f6d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_527b5576ab0d1f6d)]
    #[bench::space_run(args = (8usize), setup = setup_native_527b5576ab0d1f6d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_527b5576ab0d1f6d)]
    #[bench::alternating(args = (10usize), setup = setup_native_527b5576ab0d1f6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_527b5576ab0d1f6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_527b5576ab0d1f6d)]
    fn native_527b5576ab0d1f6d(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_527b5576ab0d1f6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_527b5576ab0d1f6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_527B5576AB0D1F6D,
        GROUP_NAME,
        "count_rust_0_2_rk_d_527b5576ab0d1f6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_527b5576ab0d1f6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_527b5576ab0d1f6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_527b5576ab0d1f6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_527b5576ab0d1f6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_527b5576ab0d1f6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_527b5576ab0d1f6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_527b5576ab0d1f6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_527b5576ab0d1f6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_527b5576ab0d1f6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_527b5576ab0d1f6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_527b5576ab0d1f6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_527b5576ab0d1f6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_527b5576ab0d1f6d)]
    fn rust_527b5576ab0d1f6d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_527b5576ab0d1f6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_527b5576ab0d1f6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_527B5576AB0D1F6D,
        GROUP_NAME,
        "count_rust_0_2_rk_d_527b5576ab0d1f6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_527b5576ab0d1f6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_527b5576ab0d1f6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_527b5576ab0d1f6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_527b5576ab0d1f6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_527b5576ab0d1f6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_527b5576ab0d1f6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_527b5576ab0d1f6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_527b5576ab0d1f6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_527b5576ab0d1f6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_527b5576ab0d1f6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_527b5576ab0d1f6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_527b5576ab0d1f6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_527b5576ab0d1f6d)]
    fn reference_527b5576ab0d1f6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_527b5576ab0d1f6d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81fbef056a3a2e23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81FBEF056A3A2E23,
        GROUP_NAME,
        "count_pcre_0_2_glass_d_81fbef056a3a2e23"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81fbef056a3a2e23)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81fbef056a3a2e23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81fbef056a3a2e23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81fbef056a3a2e23)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81fbef056a3a2e23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81fbef056a3a2e23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81fbef056a3a2e23)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81fbef056a3a2e23)]
    #[bench::space_run(args = (8usize), setup = setup_native_81fbef056a3a2e23)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81fbef056a3a2e23)]
    #[bench::alternating(args = (10usize), setup = setup_native_81fbef056a3a2e23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81fbef056a3a2e23)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81fbef056a3a2e23)]
    fn native_81fbef056a3a2e23(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81fbef056a3a2e23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81fbef056a3a2e23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81FBEF056A3A2E23,
        GROUP_NAME,
        "count_rust_0_2_glass_d_81fbef056a3a2e23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81fbef056a3a2e23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81fbef056a3a2e23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81fbef056a3a2e23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81fbef056a3a2e23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81fbef056a3a2e23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81fbef056a3a2e23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81fbef056a3a2e23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81fbef056a3a2e23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81fbef056a3a2e23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81fbef056a3a2e23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81fbef056a3a2e23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81fbef056a3a2e23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81fbef056a3a2e23)]
    fn rust_81fbef056a3a2e23(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81fbef056a3a2e23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81fbef056a3a2e23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81FBEF056A3A2E23,
        GROUP_NAME,
        "count_rust_0_2_glass_d_81fbef056a3a2e23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81fbef056a3a2e23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81fbef056a3a2e23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81fbef056a3a2e23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81fbef056a3a2e23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81fbef056a3a2e23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81fbef056a3a2e23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81fbef056a3a2e23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81fbef056a3a2e23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81fbef056a3a2e23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81fbef056a3a2e23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81fbef056a3a2e23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81fbef056a3a2e23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81fbef056a3a2e23)]
    fn reference_81fbef056a3a2e23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81fbef056a3a2e23"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b08800ccbba44c83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B08800CCBBA44C83,
        GROUP_NAME,
        "count_pcre_0_2_ax5_d_b08800ccbba44c83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b08800ccbba44c83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b08800ccbba44c83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b08800ccbba44c83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b08800ccbba44c83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b08800ccbba44c83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b08800ccbba44c83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b08800ccbba44c83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b08800ccbba44c83)]
    #[bench::space_run(args = (8usize), setup = setup_native_b08800ccbba44c83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b08800ccbba44c83)]
    #[bench::alternating(args = (10usize), setup = setup_native_b08800ccbba44c83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b08800ccbba44c83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b08800ccbba44c83)]
    fn native_b08800ccbba44c83(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b08800ccbba44c83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b08800ccbba44c83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B08800CCBBA44C83,
        GROUP_NAME,
        "count_rust_0_2_ax5_d_b08800ccbba44c83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b08800ccbba44c83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b08800ccbba44c83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b08800ccbba44c83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b08800ccbba44c83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b08800ccbba44c83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b08800ccbba44c83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b08800ccbba44c83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b08800ccbba44c83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b08800ccbba44c83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b08800ccbba44c83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b08800ccbba44c83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b08800ccbba44c83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b08800ccbba44c83)]
    fn rust_b08800ccbba44c83(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b08800ccbba44c83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b08800ccbba44c83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B08800CCBBA44C83,
        GROUP_NAME,
        "count_rust_0_2_ax5_d_b08800ccbba44c83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b08800ccbba44c83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b08800ccbba44c83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b08800ccbba44c83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b08800ccbba44c83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b08800ccbba44c83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b08800ccbba44c83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b08800ccbba44c83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b08800ccbba44c83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b08800ccbba44c83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b08800ccbba44c83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b08800ccbba44c83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b08800ccbba44c83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b08800ccbba44c83)]
    fn reference_b08800ccbba44c83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b08800ccbba44c83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0a4dd6f9b0c1326(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0A4DD6F9B0C1326,
        GROUP_NAME,
        "count_pcre_0_2_tp_d_d0a4dd6f9b0c1326"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0a4dd6f9b0c1326)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0a4dd6f9b0c1326)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0a4dd6f9b0c1326)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0a4dd6f9b0c1326)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0a4dd6f9b0c1326)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0a4dd6f9b0c1326)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0a4dd6f9b0c1326)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0a4dd6f9b0c1326)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0a4dd6f9b0c1326)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0a4dd6f9b0c1326)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0a4dd6f9b0c1326)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0a4dd6f9b0c1326)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0a4dd6f9b0c1326)]
    fn native_d0a4dd6f9b0c1326(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0a4dd6f9b0c1326"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0a4dd6f9b0c1326(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0A4DD6F9B0C1326,
        GROUP_NAME,
        "count_rust_0_2_tp_d_d0a4dd6f9b0c1326"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0a4dd6f9b0c1326)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0a4dd6f9b0c1326)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0a4dd6f9b0c1326)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0a4dd6f9b0c1326)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0a4dd6f9b0c1326)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0a4dd6f9b0c1326)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0a4dd6f9b0c1326)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0a4dd6f9b0c1326)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0a4dd6f9b0c1326)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0a4dd6f9b0c1326)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0a4dd6f9b0c1326)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0a4dd6f9b0c1326)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0a4dd6f9b0c1326)]
    fn rust_d0a4dd6f9b0c1326(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0a4dd6f9b0c1326"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0a4dd6f9b0c1326(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0A4DD6F9B0C1326,
        GROUP_NAME,
        "count_rust_0_2_tp_d_d0a4dd6f9b0c1326"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0a4dd6f9b0c1326)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0a4dd6f9b0c1326)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0a4dd6f9b0c1326)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0a4dd6f9b0c1326)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0a4dd6f9b0c1326)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0a4dd6f9b0c1326)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0a4dd6f9b0c1326)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0a4dd6f9b0c1326)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0a4dd6f9b0c1326)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0a4dd6f9b0c1326)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0a4dd6f9b0c1326)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0a4dd6f9b0c1326)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0a4dd6f9b0c1326)]
    fn reference_d0a4dd6f9b0c1326(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0a4dd6f9b0c1326"
        );
        std::hint::black_box(result)
    }
    fn setup_native_662a52f9cf50abbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_662A52F9CF50ABBC,
        GROUP_NAME,
        "count_pcre_0_2_n_d_662a52f9cf50abbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_662a52f9cf50abbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_662a52f9cf50abbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_662a52f9cf50abbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_662a52f9cf50abbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_662a52f9cf50abbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_662a52f9cf50abbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_662a52f9cf50abbc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_662a52f9cf50abbc)]
    #[bench::space_run(args = (8usize), setup = setup_native_662a52f9cf50abbc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_662a52f9cf50abbc)]
    #[bench::alternating(args = (10usize), setup = setup_native_662a52f9cf50abbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_662a52f9cf50abbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_662a52f9cf50abbc)]
    fn native_662a52f9cf50abbc(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_662a52f9cf50abbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_662a52f9cf50abbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_662A52F9CF50ABBC,
        GROUP_NAME,
        "count_rust_0_2_n_d_662a52f9cf50abbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_662a52f9cf50abbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_662a52f9cf50abbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_662a52f9cf50abbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_662a52f9cf50abbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_662a52f9cf50abbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_662a52f9cf50abbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_662a52f9cf50abbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_662a52f9cf50abbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_662a52f9cf50abbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_662a52f9cf50abbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_662a52f9cf50abbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_662a52f9cf50abbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_662a52f9cf50abbc)]
    fn rust_662a52f9cf50abbc(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_662a52f9cf50abbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_662a52f9cf50abbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_662A52F9CF50ABBC,
        GROUP_NAME,
        "count_rust_0_2_n_d_662a52f9cf50abbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_662a52f9cf50abbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_662a52f9cf50abbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_662a52f9cf50abbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_662a52f9cf50abbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_662a52f9cf50abbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_662a52f9cf50abbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_662a52f9cf50abbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_662a52f9cf50abbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_662a52f9cf50abbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_662a52f9cf50abbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_662a52f9cf50abbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_662a52f9cf50abbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_662a52f9cf50abbc)]
    fn reference_662a52f9cf50abbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_662a52f9cf50abbc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_450b13a7131a9592(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_450B13A7131A9592,
        GROUP_NAME,
        "count_pcre_0_2_tm_sm_450b13a7131a9592"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_450b13a7131a9592)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_450b13a7131a9592)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_450b13a7131a9592)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_450b13a7131a9592)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_450b13a7131a9592)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_450b13a7131a9592)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_450b13a7131a9592)]
    #[bench::zero_run(args = (7usize), setup = setup_native_450b13a7131a9592)]
    #[bench::space_run(args = (8usize), setup = setup_native_450b13a7131a9592)]
    #[bench::newline_run(args = (9usize), setup = setup_native_450b13a7131a9592)]
    #[bench::alternating(args = (10usize), setup = setup_native_450b13a7131a9592)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_450b13a7131a9592)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_450b13a7131a9592)]
    fn native_450b13a7131a9592(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_450b13a7131a9592"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_450b13a7131a9592(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_450B13A7131A9592,
        GROUP_NAME,
        "count_rust_0_2_tm_sm_450b13a7131a9592"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_450b13a7131a9592)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_450b13a7131a9592)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_450b13a7131a9592)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_450b13a7131a9592)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_450b13a7131a9592)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_450b13a7131a9592)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_450b13a7131a9592)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_450b13a7131a9592)]
    #[bench::space_run(args = (8usize), setup = setup_rust_450b13a7131a9592)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_450b13a7131a9592)]
    #[bench::alternating(args = (10usize), setup = setup_rust_450b13a7131a9592)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_450b13a7131a9592)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_450b13a7131a9592)]
    fn rust_450b13a7131a9592(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_450b13a7131a9592"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_450b13a7131a9592(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_450B13A7131A9592,
        GROUP_NAME,
        "count_rust_0_2_tm_sm_450b13a7131a9592"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_450b13a7131a9592)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_450b13a7131a9592)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_450b13a7131a9592)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_450b13a7131a9592)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_450b13a7131a9592)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_450b13a7131a9592)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_450b13a7131a9592)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_450b13a7131a9592)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_450b13a7131a9592)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_450b13a7131a9592)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_450b13a7131a9592)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_450b13a7131a9592)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_450b13a7131a9592)]
    fn reference_450b13a7131a9592(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_450b13a7131a9592"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c10120eb22236724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C10120EB22236724,
        GROUP_NAME,
        "count_pcre_0_2_sn_d_c10120eb22236724"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c10120eb22236724)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c10120eb22236724)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c10120eb22236724)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c10120eb22236724)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c10120eb22236724)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c10120eb22236724)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c10120eb22236724)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c10120eb22236724)]
    #[bench::space_run(args = (8usize), setup = setup_native_c10120eb22236724)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c10120eb22236724)]
    #[bench::alternating(args = (10usize), setup = setup_native_c10120eb22236724)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c10120eb22236724)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c10120eb22236724)]
    fn native_c10120eb22236724(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c10120eb22236724"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c10120eb22236724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C10120EB22236724,
        GROUP_NAME,
        "count_rust_0_2_sn_d_c10120eb22236724"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c10120eb22236724)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c10120eb22236724)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c10120eb22236724)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c10120eb22236724)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c10120eb22236724)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c10120eb22236724)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c10120eb22236724)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c10120eb22236724)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c10120eb22236724)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c10120eb22236724)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c10120eb22236724)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c10120eb22236724)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c10120eb22236724)]
    fn rust_c10120eb22236724(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c10120eb22236724"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c10120eb22236724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C10120EB22236724,
        GROUP_NAME,
        "count_rust_0_2_sn_d_c10120eb22236724"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c10120eb22236724)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c10120eb22236724)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c10120eb22236724)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c10120eb22236724)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c10120eb22236724)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c10120eb22236724)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c10120eb22236724)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c10120eb22236724)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c10120eb22236724)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c10120eb22236724)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c10120eb22236724)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c10120eb22236724)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c10120eb22236724)]
    fn reference_c10120eb22236724(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c10120eb22236724"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d65059ac96074090(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D65059AC96074090,
        GROUP_NAME,
        "count_pcre_0_2_tp_d_d65059ac96074090"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d65059ac96074090)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d65059ac96074090)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d65059ac96074090)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d65059ac96074090)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d65059ac96074090)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d65059ac96074090)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d65059ac96074090)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d65059ac96074090)]
    #[bench::space_run(args = (8usize), setup = setup_native_d65059ac96074090)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d65059ac96074090)]
    #[bench::alternating(args = (10usize), setup = setup_native_d65059ac96074090)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d65059ac96074090)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d65059ac96074090)]
    fn native_d65059ac96074090(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d65059ac96074090"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d65059ac96074090(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D65059AC96074090,
        GROUP_NAME,
        "count_rust_0_2_tp_d_d65059ac96074090"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d65059ac96074090)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d65059ac96074090)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d65059ac96074090)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d65059ac96074090)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d65059ac96074090)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d65059ac96074090)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d65059ac96074090)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d65059ac96074090)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d65059ac96074090)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d65059ac96074090)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d65059ac96074090)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d65059ac96074090)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d65059ac96074090)]
    fn rust_d65059ac96074090(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d65059ac96074090"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d65059ac96074090(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D65059AC96074090,
        GROUP_NAME,
        "count_rust_0_2_tp_d_d65059ac96074090"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d65059ac96074090)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d65059ac96074090)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d65059ac96074090)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d65059ac96074090)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d65059ac96074090)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d65059ac96074090)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d65059ac96074090)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d65059ac96074090)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d65059ac96074090)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d65059ac96074090)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d65059ac96074090)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d65059ac96074090)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d65059ac96074090)]
    fn reference_d65059ac96074090(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d65059ac96074090"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04ad7664f1d39d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04AD7664F1D39D66,
        GROUP_NAME,
        "count_pcre_0_2_infobar_1_04ad7664f1d39d66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04ad7664f1d39d66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04ad7664f1d39d66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04ad7664f1d39d66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04ad7664f1d39d66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04ad7664f1d39d66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04ad7664f1d39d66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04ad7664f1d39d66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04ad7664f1d39d66)]
    #[bench::space_run(args = (8usize), setup = setup_native_04ad7664f1d39d66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04ad7664f1d39d66)]
    #[bench::alternating(args = (10usize), setup = setup_native_04ad7664f1d39d66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04ad7664f1d39d66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04ad7664f1d39d66)]
    fn native_04ad7664f1d39d66(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04ad7664f1d39d66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04ad7664f1d39d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04AD7664F1D39D66,
        GROUP_NAME,
        "count_rust_0_2_infobar_1_04ad7664f1d39d66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04ad7664f1d39d66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04ad7664f1d39d66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04ad7664f1d39d66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04ad7664f1d39d66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04ad7664f1d39d66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04ad7664f1d39d66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04ad7664f1d39d66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04ad7664f1d39d66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04ad7664f1d39d66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04ad7664f1d39d66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04ad7664f1d39d66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04ad7664f1d39d66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04ad7664f1d39d66)]
    fn rust_04ad7664f1d39d66(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04ad7664f1d39d66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04ad7664f1d39d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04AD7664F1D39D66,
        GROUP_NAME,
        "count_rust_0_2_infobar_1_04ad7664f1d39d66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04ad7664f1d39d66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04ad7664f1d39d66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04ad7664f1d39d66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04ad7664f1d39d66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04ad7664f1d39d66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04ad7664f1d39d66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04ad7664f1d39d66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04ad7664f1d39d66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04ad7664f1d39d66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04ad7664f1d39d66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04ad7664f1d39d66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04ad7664f1d39d66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04ad7664f1d39d66)]
    fn reference_04ad7664f1d39d66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04ad7664f1d39d66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_347f742b19abb714(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_347F742B19ABB714,
        GROUP_NAME,
        "count_pcre_0_2_mob_1_347f742b19abb714"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_347f742b19abb714)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_347f742b19abb714)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_347f742b19abb714)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_347f742b19abb714)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_347f742b19abb714)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_347f742b19abb714)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_347f742b19abb714)]
    #[bench::zero_run(args = (7usize), setup = setup_native_347f742b19abb714)]
    #[bench::space_run(args = (8usize), setup = setup_native_347f742b19abb714)]
    #[bench::newline_run(args = (9usize), setup = setup_native_347f742b19abb714)]
    #[bench::alternating(args = (10usize), setup = setup_native_347f742b19abb714)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_347f742b19abb714)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_347f742b19abb714)]
    fn native_347f742b19abb714(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_347f742b19abb714"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_347f742b19abb714(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_347F742B19ABB714,
        GROUP_NAME,
        "count_rust_0_2_mob_1_347f742b19abb714"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_347f742b19abb714)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_347f742b19abb714)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_347f742b19abb714)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_347f742b19abb714)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_347f742b19abb714)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_347f742b19abb714)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_347f742b19abb714)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_347f742b19abb714)]
    #[bench::space_run(args = (8usize), setup = setup_rust_347f742b19abb714)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_347f742b19abb714)]
    #[bench::alternating(args = (10usize), setup = setup_rust_347f742b19abb714)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_347f742b19abb714)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_347f742b19abb714)]
    fn rust_347f742b19abb714(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_347f742b19abb714"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_347f742b19abb714(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_347F742B19ABB714,
        GROUP_NAME,
        "count_rust_0_2_mob_1_347f742b19abb714"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_347f742b19abb714)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_347f742b19abb714)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_347f742b19abb714)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_347f742b19abb714)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_347f742b19abb714)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_347f742b19abb714)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_347f742b19abb714)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_347f742b19abb714)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_347f742b19abb714)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_347f742b19abb714)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_347f742b19abb714)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_347f742b19abb714)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_347f742b19abb714)]
    fn reference_347f742b19abb714(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_347f742b19abb714"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72c35341c98fc67a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72C35341C98FC67A,
        GROUP_NAME,
        "count_pcre_0_2_dslide_1_72c35341c98fc67a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72c35341c98fc67a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72c35341c98fc67a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72c35341c98fc67a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72c35341c98fc67a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72c35341c98fc67a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72c35341c98fc67a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72c35341c98fc67a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72c35341c98fc67a)]
    #[bench::space_run(args = (8usize), setup = setup_native_72c35341c98fc67a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72c35341c98fc67a)]
    #[bench::alternating(args = (10usize), setup = setup_native_72c35341c98fc67a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72c35341c98fc67a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72c35341c98fc67a)]
    fn native_72c35341c98fc67a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72c35341c98fc67a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72c35341c98fc67a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72C35341C98FC67A,
        GROUP_NAME,
        "count_rust_0_2_dslide_1_72c35341c98fc67a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72c35341c98fc67a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72c35341c98fc67a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72c35341c98fc67a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72c35341c98fc67a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72c35341c98fc67a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72c35341c98fc67a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72c35341c98fc67a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72c35341c98fc67a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72c35341c98fc67a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72c35341c98fc67a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72c35341c98fc67a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72c35341c98fc67a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72c35341c98fc67a)]
    fn rust_72c35341c98fc67a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72c35341c98fc67a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72c35341c98fc67a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72C35341C98FC67A,
        GROUP_NAME,
        "count_rust_0_2_dslide_1_72c35341c98fc67a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72c35341c98fc67a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72c35341c98fc67a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72c35341c98fc67a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72c35341c98fc67a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72c35341c98fc67a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72c35341c98fc67a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72c35341c98fc67a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72c35341c98fc67a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72c35341c98fc67a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72c35341c98fc67a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72c35341c98fc67a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72c35341c98fc67a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72c35341c98fc67a)]
    fn reference_72c35341c98fc67a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72c35341c98fc67a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78bbc7c2fc7093ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78BBC7C2FC7093ED,
        GROUP_NAME,
        "count_pcre_0_2_maxwell_1_78bbc7c2fc7093ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78bbc7c2fc7093ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78bbc7c2fc7093ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78bbc7c2fc7093ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78bbc7c2fc7093ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78bbc7c2fc7093ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78bbc7c2fc7093ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78bbc7c2fc7093ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78bbc7c2fc7093ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_78bbc7c2fc7093ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78bbc7c2fc7093ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_78bbc7c2fc7093ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78bbc7c2fc7093ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78bbc7c2fc7093ed)]
    fn native_78bbc7c2fc7093ed(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78bbc7c2fc7093ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78bbc7c2fc7093ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78BBC7C2FC7093ED,
        GROUP_NAME,
        "count_rust_0_2_maxwell_1_78bbc7c2fc7093ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78bbc7c2fc7093ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78bbc7c2fc7093ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78bbc7c2fc7093ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78bbc7c2fc7093ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78bbc7c2fc7093ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78bbc7c2fc7093ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78bbc7c2fc7093ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78bbc7c2fc7093ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78bbc7c2fc7093ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78bbc7c2fc7093ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78bbc7c2fc7093ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78bbc7c2fc7093ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78bbc7c2fc7093ed)]
    fn rust_78bbc7c2fc7093ed(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78bbc7c2fc7093ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78bbc7c2fc7093ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78BBC7C2FC7093ED,
        GROUP_NAME,
        "count_rust_0_2_maxwell_1_78bbc7c2fc7093ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78bbc7c2fc7093ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78bbc7c2fc7093ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78bbc7c2fc7093ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78bbc7c2fc7093ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78bbc7c2fc7093ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78bbc7c2fc7093ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78bbc7c2fc7093ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78bbc7c2fc7093ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78bbc7c2fc7093ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78bbc7c2fc7093ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78bbc7c2fc7093ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78bbc7c2fc7093ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78bbc7c2fc7093ed)]
    fn reference_78bbc7c2fc7093ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78bbc7c2fc7093ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c5b250bdbef0974(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C5B250BDBEF0974,
        GROUP_NAME,
        "count_pcre_0_2_onepad_1_9c5b250bdbef0974"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c5b250bdbef0974)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c5b250bdbef0974)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c5b250bdbef0974)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c5b250bdbef0974)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c5b250bdbef0974)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c5b250bdbef0974)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c5b250bdbef0974)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c5b250bdbef0974)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c5b250bdbef0974)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c5b250bdbef0974)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c5b250bdbef0974)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c5b250bdbef0974)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c5b250bdbef0974)]
    fn native_9c5b250bdbef0974(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c5b250bdbef0974"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c5b250bdbef0974(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C5B250BDBEF0974,
        GROUP_NAME,
        "count_rust_0_2_onepad_1_9c5b250bdbef0974"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c5b250bdbef0974)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c5b250bdbef0974)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c5b250bdbef0974)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c5b250bdbef0974)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c5b250bdbef0974)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c5b250bdbef0974)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c5b250bdbef0974)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c5b250bdbef0974)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c5b250bdbef0974)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c5b250bdbef0974)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c5b250bdbef0974)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c5b250bdbef0974)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c5b250bdbef0974)]
    fn rust_9c5b250bdbef0974(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c5b250bdbef0974"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c5b250bdbef0974(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C5B250BDBEF0974,
        GROUP_NAME,
        "count_rust_0_2_onepad_1_9c5b250bdbef0974"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c5b250bdbef0974)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c5b250bdbef0974)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c5b250bdbef0974)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c5b250bdbef0974)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c5b250bdbef0974)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c5b250bdbef0974)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c5b250bdbef0974)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c5b250bdbef0974)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c5b250bdbef0974)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c5b250bdbef0974)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c5b250bdbef0974)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c5b250bdbef0974)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c5b250bdbef0974)]
    fn reference_9c5b250bdbef0974(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c5b250bdbef0974"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2eab032a0f44dff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2EAB032A0F44DFF,
        GROUP_NAME,
        "count_pcre_0_2_andromax_1_b2eab032a0f44dff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2eab032a0f44dff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2eab032a0f44dff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2eab032a0f44dff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2eab032a0f44dff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2eab032a0f44dff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2eab032a0f44dff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2eab032a0f44dff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2eab032a0f44dff)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2eab032a0f44dff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2eab032a0f44dff)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2eab032a0f44dff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2eab032a0f44dff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2eab032a0f44dff)]
    fn native_b2eab032a0f44dff(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2eab032a0f44dff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2eab032a0f44dff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2EAB032A0F44DFF,
        GROUP_NAME,
        "count_rust_0_2_andromax_1_b2eab032a0f44dff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2eab032a0f44dff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2eab032a0f44dff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2eab032a0f44dff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2eab032a0f44dff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2eab032a0f44dff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2eab032a0f44dff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2eab032a0f44dff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2eab032a0f44dff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2eab032a0f44dff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2eab032a0f44dff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2eab032a0f44dff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2eab032a0f44dff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2eab032a0f44dff)]
    fn rust_b2eab032a0f44dff(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2eab032a0f44dff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2eab032a0f44dff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2EAB032A0F44DFF,
        GROUP_NAME,
        "count_rust_0_2_andromax_1_b2eab032a0f44dff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2eab032a0f44dff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2eab032a0f44dff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2eab032a0f44dff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2eab032a0f44dff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2eab032a0f44dff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2eab032a0f44dff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2eab032a0f44dff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2eab032a0f44dff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2eab032a0f44dff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2eab032a0f44dff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2eab032a0f44dff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2eab032a0f44dff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2eab032a0f44dff)]
    fn reference_b2eab032a0f44dff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2eab032a0f44dff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc798397f330e892(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC798397F330E892,
        GROUP_NAME,
        "count_pcre_0_2_xperia_1_bc798397f330e892"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc798397f330e892)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc798397f330e892)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc798397f330e892)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc798397f330e892)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc798397f330e892)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc798397f330e892)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc798397f330e892)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc798397f330e892)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc798397f330e892)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc798397f330e892)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc798397f330e892)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc798397f330e892)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc798397f330e892)]
    fn native_bc798397f330e892(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc798397f330e892"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc798397f330e892(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC798397F330E892,
        GROUP_NAME,
        "count_rust_0_2_xperia_1_bc798397f330e892"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc798397f330e892)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc798397f330e892)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc798397f330e892)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc798397f330e892)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc798397f330e892)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc798397f330e892)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc798397f330e892)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc798397f330e892)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc798397f330e892)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc798397f330e892)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc798397f330e892)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc798397f330e892)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc798397f330e892)]
    fn rust_bc798397f330e892(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc798397f330e892"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc798397f330e892(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC798397F330E892,
        GROUP_NAME,
        "count_rust_0_2_xperia_1_bc798397f330e892"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc798397f330e892)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc798397f330e892)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc798397f330e892)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc798397f330e892)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc798397f330e892)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc798397f330e892)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc798397f330e892)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc798397f330e892)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc798397f330e892)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc798397f330e892)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc798397f330e892)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc798397f330e892)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc798397f330e892)]
    fn reference_bc798397f330e892(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc798397f330e892"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be326501b61cf0ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE326501B61CF0EF,
        GROUP_NAME,
        "count_pcre_0_2_at_as_be326501b61cf0ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be326501b61cf0ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be326501b61cf0ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be326501b61cf0ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be326501b61cf0ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be326501b61cf0ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be326501b61cf0ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be326501b61cf0ef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be326501b61cf0ef)]
    #[bench::space_run(args = (8usize), setup = setup_native_be326501b61cf0ef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be326501b61cf0ef)]
    #[bench::alternating(args = (10usize), setup = setup_native_be326501b61cf0ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be326501b61cf0ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be326501b61cf0ef)]
    fn native_be326501b61cf0ef(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be326501b61cf0ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be326501b61cf0ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE326501B61CF0EF,
        GROUP_NAME,
        "count_rust_0_2_at_as_be326501b61cf0ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be326501b61cf0ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be326501b61cf0ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be326501b61cf0ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be326501b61cf0ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be326501b61cf0ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be326501b61cf0ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be326501b61cf0ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be326501b61cf0ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be326501b61cf0ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be326501b61cf0ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be326501b61cf0ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be326501b61cf0ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be326501b61cf0ef)]
    fn rust_be326501b61cf0ef(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be326501b61cf0ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be326501b61cf0ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE326501B61CF0EF,
        GROUP_NAME,
        "count_rust_0_2_at_as_be326501b61cf0ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be326501b61cf0ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be326501b61cf0ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be326501b61cf0ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be326501b61cf0ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be326501b61cf0ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be326501b61cf0ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be326501b61cf0ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be326501b61cf0ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be326501b61cf0ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be326501b61cf0ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be326501b61cf0ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be326501b61cf0ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be326501b61cf0ef)]
    fn reference_be326501b61cf0ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be326501b61cf0ef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c53e28f8ea3361e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C53E28F8EA3361E7,
        GROUP_NAME,
        "count_pcre_0_2_momo_1_c53e28f8ea3361e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c53e28f8ea3361e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c53e28f8ea3361e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c53e28f8ea3361e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c53e28f8ea3361e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c53e28f8ea3361e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c53e28f8ea3361e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c53e28f8ea3361e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c53e28f8ea3361e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_c53e28f8ea3361e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c53e28f8ea3361e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_c53e28f8ea3361e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c53e28f8ea3361e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c53e28f8ea3361e7)]
    fn native_c53e28f8ea3361e7(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c53e28f8ea3361e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c53e28f8ea3361e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C53E28F8EA3361E7,
        GROUP_NAME,
        "count_rust_0_2_momo_1_c53e28f8ea3361e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c53e28f8ea3361e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c53e28f8ea3361e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c53e28f8ea3361e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c53e28f8ea3361e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c53e28f8ea3361e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c53e28f8ea3361e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c53e28f8ea3361e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c53e28f8ea3361e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c53e28f8ea3361e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c53e28f8ea3361e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c53e28f8ea3361e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c53e28f8ea3361e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c53e28f8ea3361e7)]
    fn rust_c53e28f8ea3361e7(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c53e28f8ea3361e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c53e28f8ea3361e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C53E28F8EA3361E7,
        GROUP_NAME,
        "count_rust_0_2_momo_1_c53e28f8ea3361e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c53e28f8ea3361e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c53e28f8ea3361e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c53e28f8ea3361e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c53e28f8ea3361e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c53e28f8ea3361e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c53e28f8ea3361e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c53e28f8ea3361e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c53e28f8ea3361e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c53e28f8ea3361e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c53e28f8ea3361e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c53e28f8ea3361e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c53e28f8ea3361e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c53e28f8ea3361e7)]
    fn reference_c53e28f8ea3361e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c53e28f8ea3361e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c73eb8373b3f3a5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C73EB8373B3F3A5F,
        GROUP_NAME,
        "count_pcre_0_2_imagine_1_c73eb8373b3f3a5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c73eb8373b3f3a5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c73eb8373b3f3a5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c73eb8373b3f3a5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c73eb8373b3f3a5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c73eb8373b3f3a5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c73eb8373b3f3a5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c73eb8373b3f3a5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c73eb8373b3f3a5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_c73eb8373b3f3a5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c73eb8373b3f3a5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_c73eb8373b3f3a5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c73eb8373b3f3a5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c73eb8373b3f3a5f)]
    fn native_c73eb8373b3f3a5f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c73eb8373b3f3a5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c73eb8373b3f3a5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C73EB8373B3F3A5F,
        GROUP_NAME,
        "count_rust_0_2_imagine_1_c73eb8373b3f3a5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c73eb8373b3f3a5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c73eb8373b3f3a5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c73eb8373b3f3a5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c73eb8373b3f3a5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c73eb8373b3f3a5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c73eb8373b3f3a5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c73eb8373b3f3a5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c73eb8373b3f3a5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c73eb8373b3f3a5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c73eb8373b3f3a5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c73eb8373b3f3a5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c73eb8373b3f3a5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c73eb8373b3f3a5f)]
    fn rust_c73eb8373b3f3a5f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c73eb8373b3f3a5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c73eb8373b3f3a5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C73EB8373B3F3A5F,
        GROUP_NAME,
        "count_rust_0_2_imagine_1_c73eb8373b3f3a5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c73eb8373b3f3a5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c73eb8373b3f3a5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c73eb8373b3f3a5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c73eb8373b3f3a5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c73eb8373b3f3a5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c73eb8373b3f3a5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c73eb8373b3f3a5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c73eb8373b3f3a5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c73eb8373b3f3a5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c73eb8373b3f3a5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c73eb8373b3f3a5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c73eb8373b3f3a5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c73eb8373b3f3a5f)]
    fn reference_c73eb8373b3f3a5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c73eb8373b3f3a5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3f6bcebf3bc5e92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3F6BCEBF3BC5E92,
        GROUP_NAME,
        "count_pcre_0_2_tolino_1_e3f6bcebf3bc5e92"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3f6bcebf3bc5e92)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3f6bcebf3bc5e92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3f6bcebf3bc5e92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3f6bcebf3bc5e92)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3f6bcebf3bc5e92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3f6bcebf3bc5e92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3f6bcebf3bc5e92)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3f6bcebf3bc5e92)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3f6bcebf3bc5e92)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3f6bcebf3bc5e92)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3f6bcebf3bc5e92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3f6bcebf3bc5e92)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3f6bcebf3bc5e92)]
    fn native_e3f6bcebf3bc5e92(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3f6bcebf3bc5e92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3f6bcebf3bc5e92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3F6BCEBF3BC5E92,
        GROUP_NAME,
        "count_rust_0_2_tolino_1_e3f6bcebf3bc5e92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3f6bcebf3bc5e92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3f6bcebf3bc5e92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3f6bcebf3bc5e92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3f6bcebf3bc5e92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3f6bcebf3bc5e92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3f6bcebf3bc5e92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3f6bcebf3bc5e92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3f6bcebf3bc5e92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3f6bcebf3bc5e92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3f6bcebf3bc5e92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3f6bcebf3bc5e92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3f6bcebf3bc5e92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3f6bcebf3bc5e92)]
    fn rust_e3f6bcebf3bc5e92(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3f6bcebf3bc5e92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3f6bcebf3bc5e92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3F6BCEBF3BC5E92,
        GROUP_NAME,
        "count_rust_0_2_tolino_1_e3f6bcebf3bc5e92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3f6bcebf3bc5e92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3f6bcebf3bc5e92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3f6bcebf3bc5e92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3f6bcebf3bc5e92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3f6bcebf3bc5e92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3f6bcebf3bc5e92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3f6bcebf3bc5e92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3f6bcebf3bc5e92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3f6bcebf3bc5e92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3f6bcebf3bc5e92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3f6bcebf3bc5e92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3f6bcebf3bc5e92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3f6bcebf3bc5e92)]
    fn reference_e3f6bcebf3bc5e92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3f6bcebf3bc5e92"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f693409b2884645a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F693409B2884645A,
        GROUP_NAME,
        "count_pcre_0_2_pad_fmd_f693409b2884645a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f693409b2884645a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f693409b2884645a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f693409b2884645a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f693409b2884645a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f693409b2884645a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f693409b2884645a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f693409b2884645a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f693409b2884645a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f693409b2884645a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f693409b2884645a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f693409b2884645a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f693409b2884645a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f693409b2884645a)]
    fn native_f693409b2884645a(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f693409b2884645a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f693409b2884645a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F693409B2884645A,
        GROUP_NAME,
        "count_rust_0_2_pad_fmd_f693409b2884645a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f693409b2884645a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f693409b2884645a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f693409b2884645a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f693409b2884645a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f693409b2884645a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f693409b2884645a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f693409b2884645a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f693409b2884645a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f693409b2884645a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f693409b2884645a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f693409b2884645a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f693409b2884645a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f693409b2884645a)]
    fn rust_f693409b2884645a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f693409b2884645a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f693409b2884645a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F693409B2884645A,
        GROUP_NAME,
        "count_rust_0_2_pad_fmd_f693409b2884645a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f693409b2884645a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f693409b2884645a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f693409b2884645a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f693409b2884645a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f693409b2884645a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f693409b2884645a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f693409b2884645a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f693409b2884645a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f693409b2884645a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f693409b2884645a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f693409b2884645a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f693409b2884645a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f693409b2884645a)]
    fn reference_f693409b2884645a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f693409b2884645a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4cdb147a093ebe86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4CDB147A093EBE86,
        GROUP_NAME,
        "count_pcre_0_2_sc_a_4cdb147a093ebe86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4cdb147a093ebe86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4cdb147a093ebe86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4cdb147a093ebe86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4cdb147a093ebe86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4cdb147a093ebe86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4cdb147a093ebe86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4cdb147a093ebe86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4cdb147a093ebe86)]
    #[bench::space_run(args = (8usize), setup = setup_native_4cdb147a093ebe86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4cdb147a093ebe86)]
    #[bench::alternating(args = (10usize), setup = setup_native_4cdb147a093ebe86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4cdb147a093ebe86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4cdb147a093ebe86)]
    fn native_4cdb147a093ebe86(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4cdb147a093ebe86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cdb147a093ebe86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CDB147A093EBE86,
        GROUP_NAME,
        "count_rust_0_2_sc_a_4cdb147a093ebe86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4cdb147a093ebe86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cdb147a093ebe86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cdb147a093ebe86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cdb147a093ebe86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cdb147a093ebe86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cdb147a093ebe86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cdb147a093ebe86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cdb147a093ebe86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cdb147a093ebe86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cdb147a093ebe86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cdb147a093ebe86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cdb147a093ebe86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cdb147a093ebe86)]
    fn rust_4cdb147a093ebe86(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cdb147a093ebe86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cdb147a093ebe86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CDB147A093EBE86,
        GROUP_NAME,
        "count_rust_0_2_sc_a_4cdb147a093ebe86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cdb147a093ebe86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cdb147a093ebe86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cdb147a093ebe86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cdb147a093ebe86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cdb147a093ebe86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cdb147a093ebe86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cdb147a093ebe86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cdb147a093ebe86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cdb147a093ebe86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cdb147a093ebe86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cdb147a093ebe86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cdb147a093ebe86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cdb147a093ebe86)]
    fn reference_4cdb147a093ebe86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cdb147a093ebe86"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6614d6d38a37dd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6614D6D38A37DD3,
        GROUP_NAME,
        "count_pcre_0_2_plt_0_c6614d6d38a37dd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6614d6d38a37dd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6614d6d38a37dd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6614d6d38a37dd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6614d6d38a37dd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6614d6d38a37dd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6614d6d38a37dd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6614d6d38a37dd3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6614d6d38a37dd3)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6614d6d38a37dd3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6614d6d38a37dd3)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6614d6d38a37dd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6614d6d38a37dd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6614d6d38a37dd3)]
    fn native_c6614d6d38a37dd3(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6614d6d38a37dd3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6614d6d38a37dd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6614D6D38A37DD3,
        GROUP_NAME,
        "count_rust_0_2_plt_0_c6614d6d38a37dd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6614d6d38a37dd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6614d6d38a37dd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6614d6d38a37dd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6614d6d38a37dd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6614d6d38a37dd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6614d6d38a37dd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6614d6d38a37dd3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6614d6d38a37dd3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6614d6d38a37dd3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6614d6d38a37dd3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6614d6d38a37dd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6614d6d38a37dd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6614d6d38a37dd3)]
    fn rust_c6614d6d38a37dd3(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6614d6d38a37dd3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6614d6d38a37dd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6614D6D38A37DD3,
        GROUP_NAME,
        "count_rust_0_2_plt_0_c6614d6d38a37dd3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6614d6d38a37dd3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6614d6d38a37dd3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6614d6d38a37dd3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6614d6d38a37dd3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6614d6d38a37dd3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6614d6d38a37dd3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6614d6d38a37dd3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6614d6d38a37dd3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6614d6d38a37dd3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6614d6d38a37dd3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6614d6d38a37dd3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6614d6d38a37dd3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6614d6d38a37dd3)]
    fn reference_c6614d6d38a37dd3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6614d6d38a37dd3"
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
                criterion::BenchmarkId::new(NATIVE_EE8B988E7A351ECE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee8b988e7a351ece(regime);
                    bencher.iter(|| native_ee8b988e7a351ece(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE8B988E7A351ECE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee8b988e7a351ece(regime);
                    bencher.iter(|| rust_ee8b988e7a351ece(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE8B988E7A351ECE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee8b988e7a351ece(regime);
                    bencher.iter(|| reference_ee8b988e7a351ece(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_518ADFED2B0801B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_518adfed2b0801b3(regime);
                    bencher.iter(|| native_518adfed2b0801b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_518ADFED2B0801B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_518adfed2b0801b3(regime);
                    bencher.iter(|| rust_518adfed2b0801b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_518ADFED2B0801B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_518adfed2b0801b3(regime);
                    bencher.iter(|| reference_518adfed2b0801b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB92CD297A9AEA59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb92cd297a9aea59(regime);
                    bencher.iter(|| native_fb92cd297a9aea59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB92CD297A9AEA59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb92cd297a9aea59(regime);
                    bencher.iter(|| rust_fb92cd297a9aea59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB92CD297A9AEA59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb92cd297a9aea59(regime);
                    bencher.iter(|| reference_fb92cd297a9aea59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF30907DECD62C9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff30907decd62c9b(regime);
                    bencher.iter(|| native_ff30907decd62c9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF30907DECD62C9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff30907decd62c9b(regime);
                    bencher.iter(|| rust_ff30907decd62c9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF30907DECD62C9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff30907decd62c9b(regime);
                    bencher.iter(|| reference_ff30907decd62c9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6517DD061DDA0A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6517dd061dda0a9(regime);
                    bencher.iter(|| native_e6517dd061dda0a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6517DD061DDA0A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6517dd061dda0a9(regime);
                    bencher.iter(|| rust_e6517dd061dda0a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6517DD061DDA0A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6517dd061dda0a9(regime);
                    bencher.iter(|| reference_e6517dd061dda0a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3022270D5B6FE91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3022270d5b6fe91(regime);
                    bencher.iter(|| native_a3022270d5b6fe91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3022270D5B6FE91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3022270d5b6fe91(regime);
                    bencher.iter(|| rust_a3022270d5b6fe91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3022270D5B6FE91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3022270d5b6fe91(regime);
                    bencher.iter(|| reference_a3022270d5b6fe91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25AD0826BB65BEBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25ad0826bb65bebe(regime);
                    bencher.iter(|| native_25ad0826bb65bebe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25AD0826BB65BEBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25ad0826bb65bebe(regime);
                    bencher.iter(|| rust_25ad0826bb65bebe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25AD0826BB65BEBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25ad0826bb65bebe(regime);
                    bencher.iter(|| reference_25ad0826bb65bebe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F79D400BC25DEE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f79d400bc25dee2(regime);
                    bencher.iter(|| native_3f79d400bc25dee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F79D400BC25DEE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f79d400bc25dee2(regime);
                    bencher.iter(|| rust_3f79d400bc25dee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F79D400BC25DEE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f79d400bc25dee2(regime);
                    bencher.iter(|| reference_3f79d400bc25dee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9F2CBF30496E2077.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f2cbf30496e2077(regime);
                    bencher.iter(|| native_9f2cbf30496e2077(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F2CBF30496E2077.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f2cbf30496e2077(regime);
                    bencher.iter(|| rust_9f2cbf30496e2077(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F2CBF30496E2077.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f2cbf30496e2077(regime);
                    bencher.iter(|| reference_9f2cbf30496e2077(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7B34D821384A935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7b34d821384a935(regime);
                    bencher.iter(|| native_a7b34d821384a935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7B34D821384A935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7b34d821384a935(regime);
                    bencher.iter(|| rust_a7b34d821384a935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7B34D821384A935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7b34d821384a935(regime);
                    bencher.iter(|| reference_a7b34d821384a935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_527B5576AB0D1F6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_527b5576ab0d1f6d(regime);
                    bencher.iter(|| native_527b5576ab0d1f6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_527B5576AB0D1F6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_527b5576ab0d1f6d(regime);
                    bencher.iter(|| rust_527b5576ab0d1f6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_527B5576AB0D1F6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_527b5576ab0d1f6d(regime);
                    bencher.iter(|| reference_527b5576ab0d1f6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81FBEF056A3A2E23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81fbef056a3a2e23(regime);
                    bencher.iter(|| native_81fbef056a3a2e23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81FBEF056A3A2E23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81fbef056a3a2e23(regime);
                    bencher.iter(|| rust_81fbef056a3a2e23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81FBEF056A3A2E23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81fbef056a3a2e23(regime);
                    bencher.iter(|| reference_81fbef056a3a2e23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B08800CCBBA44C83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b08800ccbba44c83(regime);
                    bencher.iter(|| native_b08800ccbba44c83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B08800CCBBA44C83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b08800ccbba44c83(regime);
                    bencher.iter(|| rust_b08800ccbba44c83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B08800CCBBA44C83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b08800ccbba44c83(regime);
                    bencher.iter(|| reference_b08800ccbba44c83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0A4DD6F9B0C1326.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0a4dd6f9b0c1326(regime);
                    bencher.iter(|| native_d0a4dd6f9b0c1326(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0A4DD6F9B0C1326.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0a4dd6f9b0c1326(regime);
                    bencher.iter(|| rust_d0a4dd6f9b0c1326(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0A4DD6F9B0C1326.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0a4dd6f9b0c1326(regime);
                    bencher.iter(|| reference_d0a4dd6f9b0c1326(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_662A52F9CF50ABBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_662a52f9cf50abbc(regime);
                    bencher.iter(|| native_662a52f9cf50abbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_662A52F9CF50ABBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_662a52f9cf50abbc(regime);
                    bencher.iter(|| rust_662a52f9cf50abbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_662A52F9CF50ABBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_662a52f9cf50abbc(regime);
                    bencher.iter(|| reference_662a52f9cf50abbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_450B13A7131A9592.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_450b13a7131a9592(regime);
                    bencher.iter(|| native_450b13a7131a9592(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_450B13A7131A9592.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_450b13a7131a9592(regime);
                    bencher.iter(|| rust_450b13a7131a9592(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_450B13A7131A9592.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_450b13a7131a9592(regime);
                    bencher.iter(|| reference_450b13a7131a9592(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C10120EB22236724.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c10120eb22236724(regime);
                    bencher.iter(|| native_c10120eb22236724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C10120EB22236724.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c10120eb22236724(regime);
                    bencher.iter(|| rust_c10120eb22236724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C10120EB22236724.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c10120eb22236724(regime);
                    bencher.iter(|| reference_c10120eb22236724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D65059AC96074090.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d65059ac96074090(regime);
                    bencher.iter(|| native_d65059ac96074090(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D65059AC96074090.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d65059ac96074090(regime);
                    bencher.iter(|| rust_d65059ac96074090(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D65059AC96074090.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d65059ac96074090(regime);
                    bencher.iter(|| reference_d65059ac96074090(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04AD7664F1D39D66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04ad7664f1d39d66(regime);
                    bencher.iter(|| native_04ad7664f1d39d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04AD7664F1D39D66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04ad7664f1d39d66(regime);
                    bencher.iter(|| rust_04ad7664f1d39d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04AD7664F1D39D66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04ad7664f1d39d66(regime);
                    bencher.iter(|| reference_04ad7664f1d39d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_347F742B19ABB714.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_347f742b19abb714(regime);
                    bencher.iter(|| native_347f742b19abb714(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_347F742B19ABB714.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_347f742b19abb714(regime);
                    bencher.iter(|| rust_347f742b19abb714(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_347F742B19ABB714.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_347f742b19abb714(regime);
                    bencher.iter(|| reference_347f742b19abb714(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72C35341C98FC67A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72c35341c98fc67a(regime);
                    bencher.iter(|| native_72c35341c98fc67a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72C35341C98FC67A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72c35341c98fc67a(regime);
                    bencher.iter(|| rust_72c35341c98fc67a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72C35341C98FC67A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72c35341c98fc67a(regime);
                    bencher.iter(|| reference_72c35341c98fc67a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78BBC7C2FC7093ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78bbc7c2fc7093ed(regime);
                    bencher.iter(|| native_78bbc7c2fc7093ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78BBC7C2FC7093ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78bbc7c2fc7093ed(regime);
                    bencher.iter(|| rust_78bbc7c2fc7093ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78BBC7C2FC7093ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78bbc7c2fc7093ed(regime);
                    bencher.iter(|| reference_78bbc7c2fc7093ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C5B250BDBEF0974.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c5b250bdbef0974(regime);
                    bencher.iter(|| native_9c5b250bdbef0974(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C5B250BDBEF0974.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c5b250bdbef0974(regime);
                    bencher.iter(|| rust_9c5b250bdbef0974(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C5B250BDBEF0974.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c5b250bdbef0974(regime);
                    bencher.iter(|| reference_9c5b250bdbef0974(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2EAB032A0F44DFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2eab032a0f44dff(regime);
                    bencher.iter(|| native_b2eab032a0f44dff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2EAB032A0F44DFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2eab032a0f44dff(regime);
                    bencher.iter(|| rust_b2eab032a0f44dff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2EAB032A0F44DFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2eab032a0f44dff(regime);
                    bencher.iter(|| reference_b2eab032a0f44dff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC798397F330E892.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc798397f330e892(regime);
                    bencher.iter(|| native_bc798397f330e892(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC798397F330E892.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc798397f330e892(regime);
                    bencher.iter(|| rust_bc798397f330e892(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC798397F330E892.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc798397f330e892(regime);
                    bencher.iter(|| reference_bc798397f330e892(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE326501B61CF0EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be326501b61cf0ef(regime);
                    bencher.iter(|| native_be326501b61cf0ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE326501B61CF0EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be326501b61cf0ef(regime);
                    bencher.iter(|| rust_be326501b61cf0ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE326501B61CF0EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be326501b61cf0ef(regime);
                    bencher.iter(|| reference_be326501b61cf0ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C53E28F8EA3361E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c53e28f8ea3361e7(regime);
                    bencher.iter(|| native_c53e28f8ea3361e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C53E28F8EA3361E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c53e28f8ea3361e7(regime);
                    bencher.iter(|| rust_c53e28f8ea3361e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C53E28F8EA3361E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c53e28f8ea3361e7(regime);
                    bencher.iter(|| reference_c53e28f8ea3361e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C73EB8373B3F3A5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c73eb8373b3f3a5f(regime);
                    bencher.iter(|| native_c73eb8373b3f3a5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C73EB8373B3F3A5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c73eb8373b3f3a5f(regime);
                    bencher.iter(|| rust_c73eb8373b3f3a5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C73EB8373B3F3A5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c73eb8373b3f3a5f(regime);
                    bencher.iter(|| reference_c73eb8373b3f3a5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3F6BCEBF3BC5E92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3f6bcebf3bc5e92(regime);
                    bencher.iter(|| native_e3f6bcebf3bc5e92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3F6BCEBF3BC5E92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3f6bcebf3bc5e92(regime);
                    bencher.iter(|| rust_e3f6bcebf3bc5e92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3F6BCEBF3BC5E92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3f6bcebf3bc5e92(regime);
                    bencher.iter(|| reference_e3f6bcebf3bc5e92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F693409B2884645A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f693409b2884645a(regime);
                    bencher.iter(|| native_f693409b2884645a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F693409B2884645A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f693409b2884645a(regime);
                    bencher.iter(|| rust_f693409b2884645a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F693409B2884645A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f693409b2884645a(regime);
                    bencher.iter(|| reference_f693409b2884645a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CDB147A093EBE86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4cdb147a093ebe86(regime);
                    bencher.iter(|| native_4cdb147a093ebe86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CDB147A093EBE86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cdb147a093ebe86(regime);
                    bencher.iter(|| rust_4cdb147a093ebe86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CDB147A093EBE86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cdb147a093ebe86(regime);
                    bencher.iter(|| reference_4cdb147a093ebe86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6614D6D38A37DD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6614d6d38a37dd3(regime);
                    bencher.iter(|| native_c6614d6d38a37dd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6614D6D38A37DD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6614d6d38a37dd3(regime);
                    bencher.iter(|| rust_c6614d6d38a37dd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6614D6D38A37DD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6614d6d38a37dd3(regime);
                    bencher.iter(|| reference_c6614d6d38a37dd3(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_EE8B988E7A351ECE , RUST_EE8B988E7A351ECE , REFERENCE_EE8B988E7A351ECE , NATIVE_518ADFED2B0801B3 , RUST_518ADFED2B0801B3 , REFERENCE_518ADFED2B0801B3 , NATIVE_FB92CD297A9AEA59 , RUST_FB92CD297A9AEA59 , REFERENCE_FB92CD297A9AEA59 , NATIVE_FF30907DECD62C9B , RUST_FF30907DECD62C9B , REFERENCE_FF30907DECD62C9B , NATIVE_E6517DD061DDA0A9 , RUST_E6517DD061DDA0A9 , REFERENCE_E6517DD061DDA0A9 , NATIVE_A3022270D5B6FE91 , RUST_A3022270D5B6FE91 , REFERENCE_A3022270D5B6FE91 , NATIVE_25AD0826BB65BEBE , RUST_25AD0826BB65BEBE , REFERENCE_25AD0826BB65BEBE , NATIVE_3F79D400BC25DEE2 , RUST_3F79D400BC25DEE2 , REFERENCE_3F79D400BC25DEE2 , NATIVE_9F2CBF30496E2077 , RUST_9F2CBF30496E2077 , REFERENCE_9F2CBF30496E2077 , NATIVE_A7B34D821384A935 , RUST_A7B34D821384A935 , REFERENCE_A7B34D821384A935 , NATIVE_527B5576AB0D1F6D , RUST_527B5576AB0D1F6D , REFERENCE_527B5576AB0D1F6D , NATIVE_81FBEF056A3A2E23 , RUST_81FBEF056A3A2E23 , REFERENCE_81FBEF056A3A2E23 , NATIVE_B08800CCBBA44C83 , RUST_B08800CCBBA44C83 , REFERENCE_B08800CCBBA44C83 , NATIVE_D0A4DD6F9B0C1326 , RUST_D0A4DD6F9B0C1326 , REFERENCE_D0A4DD6F9B0C1326 , NATIVE_662A52F9CF50ABBC , RUST_662A52F9CF50ABBC , REFERENCE_662A52F9CF50ABBC , NATIVE_450B13A7131A9592 , RUST_450B13A7131A9592 , REFERENCE_450B13A7131A9592 , NATIVE_C10120EB22236724 , RUST_C10120EB22236724 , REFERENCE_C10120EB22236724 , NATIVE_D65059AC96074090 , RUST_D65059AC96074090 , REFERENCE_D65059AC96074090 , NATIVE_04AD7664F1D39D66 , RUST_04AD7664F1D39D66 , REFERENCE_04AD7664F1D39D66 , NATIVE_347F742B19ABB714 , RUST_347F742B19ABB714 , REFERENCE_347F742B19ABB714 , NATIVE_72C35341C98FC67A , RUST_72C35341C98FC67A , REFERENCE_72C35341C98FC67A , NATIVE_78BBC7C2FC7093ED , RUST_78BBC7C2FC7093ED , REFERENCE_78BBC7C2FC7093ED , NATIVE_9C5B250BDBEF0974 , RUST_9C5B250BDBEF0974 , REFERENCE_9C5B250BDBEF0974 , NATIVE_B2EAB032A0F44DFF , RUST_B2EAB032A0F44DFF , REFERENCE_B2EAB032A0F44DFF , NATIVE_BC798397F330E892 , RUST_BC798397F330E892 , REFERENCE_BC798397F330E892 , NATIVE_BE326501B61CF0EF , RUST_BE326501B61CF0EF , REFERENCE_BE326501B61CF0EF , NATIVE_C53E28F8EA3361E7 , RUST_C53E28F8EA3361E7 , REFERENCE_C53E28F8EA3361E7 , NATIVE_C73EB8373B3F3A5F , RUST_C73EB8373B3F3A5F , REFERENCE_C73EB8373B3F3A5F , NATIVE_E3F6BCEBF3BC5E92 , RUST_E3F6BCEBF3BC5E92 , REFERENCE_E3F6BCEBF3BC5E92 , NATIVE_F693409B2884645A , RUST_F693409B2884645A , REFERENCE_F693409B2884645A , NATIVE_4CDB147A093EBE86 , RUST_4CDB147A093EBE86 , REFERENCE_4CDB147A093EBE86 , NATIVE_C6614D6D38A37DD3 , RUST_C6614D6D38A37DD3 , REFERENCE_C6614D6D38A37DD3] , } , } ,);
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
