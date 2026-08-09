//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_005";
regexity::regex!(
    Native0,
    "; {0,2}(ISW11M)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "; {0,2}(ISW11M)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "; {0,2}(IS12M)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "; {0,2}(IS12M)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; {0,2}(LT-NA7)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; {0,2}(LT-NA7)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "; {0,2}(IS11S)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "; {0,2}(IS11S)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "; {0,2}(IS11N)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "; {0,2}(IS11N)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "; {0,2}(ISW11HT)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "; {0,2}(ISW11HT)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "; {0,2}(TAB-1012)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "; {0,2}(TAB-1012)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "; {0,2}(A1601)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "; {0,2}(A1601)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "; {0,2}(G1)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "; {0,2}(G1)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "; {0,2}(TA1013)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "; {0,2}(TA1013)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "; {0,2}(HT-03A)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "; {0,2}(HT-03A)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "; {0,2}(ISW11F)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "; {0,2}(ISW11F)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "; {0,2}(ISW11SC)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "; {0,2}(ISW11SC)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "; {0,2}(001DL)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "; {0,2}(001DL)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "; {0,2}(A13-MID)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "; {0,2}(A13-MID)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "; {0,2}(BOBBY)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "; {0,2}(BOBBY)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "; {0,2}(ISW13HT)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "; {0,2}(ISW13HT)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "; {0,2}(NW-Z1000Series)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "; {0,2}(NW-Z1000Series)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "; {0,2}(IS11CA)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "; {0,2}(IS11CA)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "; {0,2}(ISW12HT)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "; {0,2}(ISW12HT)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "; {0,2}(IS11LG)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "; {0,2}(IS11LG)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "; {0,2}(SX7\\-PEARL\\.GmbH)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "; {0,2}(SX7\\-PEARL\\.GmbH)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; {0,2}(ISW11K)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; {0,2}(ISW11K)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "; {0,2}(IS04)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "; {0,2}(IS04)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "; {0,2}(Mini-3iX)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "; {0,2}(Mini-3iX)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "; {0,2}(PAD1016)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "; {0,2}(PAD1016)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "; {0,2}(PlayBook)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "; {0,2}(PlayBook)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; {0,2}(MS[45][0-9]{3}|MID0[568][NS]?|MID[1-9]|MID[78]0[1-9]|MID970[1-9]|MID100[1-9])(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; {0,2}(MS[45][0-9]{3}|MID0[568][NS]?|MID[1-9]|MID[78]0[1-9]|MID970[1-9]|MID100[1-9])(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "; ?(Cloud[ _]Z5|z1000|Z99 2G|z99|z930|z999|z990|z909|Z919|z900)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "; ?(Cloud[ _]Z5|z1000|Z99 2G|z99|z930|z999|z990|z909|Z919|z900)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "; {0,2}(ALLVIEW[ _]?|Allview[ _]?|)(AX1_Shine|AX2_Frenzy)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "; {0,2}(ALLVIEW[ _]?|Allview[ _]?|)(AX1_Shine|AX2_Frenzy)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "; {0,2}(A502\\+?|A936|A603|X1|X2)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "; {0,2}(A502\\+?|A936|A603|X1|X2)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "; {0,2}(Motoroi ?x|Droid X|DROIDX) Build",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "; {0,2}(Motoroi ?x|Droid X|DROIDX) Build",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3968usize,
        id: "3648fe61a7e640c0",
        pattern: "; {0,2}(ISW11M)(?: Build|\\) AppleWebKit)",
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
        index: 3963usize,
        id: "3a19f5eba0f35e00",
        pattern: "; {0,2}(IS12M)(?: Build|\\) AppleWebKit)",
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
        index: 3985usize,
        id: "3a7ed1f3b862fa7d",
        pattern: "; {0,2}(LT-NA7)(?: Build|\\) AppleWebKit)",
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
        index: 3961usize,
        id: "423fdb9ed5a5f165",
        pattern: "; {0,2}(IS11S)(?: Build|\\) AppleWebKit)",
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
        index: 3959usize,
        id: "44f9277bded53576",
        pattern: "; {0,2}(IS11N)(?: Build|\\) AppleWebKit)",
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
        index: 3966usize,
        id: "4e31fb67859f6459",
        pattern: "; {0,2}(ISW11HT)(?: Build|\\) AppleWebKit)",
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
        index: 4082usize,
        id: "5b1ead07f21bd9ea",
        pattern: "; {0,2}(TAB-1012)(?: Build|\\) AppleWebKit)",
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
        index: 3868usize,
        id: "638c56f34e7d00bd",
        pattern: "; {0,2}(A1601)(?: Build|\\) AppleWebKit)",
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
        index: 3926usize,
        id: "6aed90d219c183ba",
        pattern: "; {0,2}(G1)(?: Build|\\) AppleWebKit)",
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
        index: 4080usize,
        id: "709d4ff20c56b648",
        pattern: "; {0,2}(TA1013)(?: Build|\\) AppleWebKit)",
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
        index: 3941usize,
        id: "8110d0ebedc03ac3",
        pattern: "; {0,2}(HT-03A)(?: Build|\\) AppleWebKit)",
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
        index: 3965usize,
        id: "86480705fede1621",
        pattern: "; {0,2}(ISW11F)(?: Build|\\) AppleWebKit)",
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
        index: 3969usize,
        id: "882787778f19b62b",
        pattern: "; {0,2}(ISW11SC)(?: Build|\\) AppleWebKit)",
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
        index: 3804usize,
        id: "8c99eb496a812931",
        pattern: "; {0,2}(001DL)(?: Build|\\) AppleWebKit)",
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
        index: 3867usize,
        id: "975062b27b2ddbe6",
        pattern: "; {0,2}(A13-MID)(?: Build|\\) AppleWebKit)",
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
        index: 3896usize,
        id: "9a695f67f8b21c4c",
        pattern: "; {0,2}(BOBBY)(?: Build|\\) AppleWebKit)",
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
        index: 3971usize,
        id: "a3f35d60dbb47e83",
        pattern: "; {0,2}(ISW13HT)(?: Build|\\) AppleWebKit)",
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
        index: 4019usize,
        id: "a6b3d638b3b4c78a",
        pattern: "; {0,2}(NW-Z1000Series)(?: Build|\\) AppleWebKit)",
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
        index: 3957usize,
        id: "b290273678980754",
        pattern: "; {0,2}(IS11CA)(?: Build|\\) AppleWebKit)",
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
        index: 3970usize,
        id: "bd37a281296f8198",
        pattern: "; {0,2}(ISW12HT)(?: Build|\\) AppleWebKit)",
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
        index: 3958usize,
        id: "bff1d871b4a6b7f5",
        pattern: "; {0,2}(IS11LG)(?: Build|\\) AppleWebKit)",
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
        index: 4065usize,
        id: "c52fe8678276bacf",
        pattern: "; {0,2}(SX7\\-PEARL\\.GmbH)(?: Build|\\) AppleWebKit)",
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
        index: 3967usize,
        id: "d5787cfb6689323a",
        pattern: "; {0,2}(ISW11K)(?: Build|\\) AppleWebKit)",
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
        index: 3955usize,
        id: "d8378e7c7b671fb2",
        pattern: "; {0,2}(IS04)(?: Build|\\) AppleWebKit)",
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
        index: 4009usize,
        id: "e9724ce10f7a6b68",
        pattern: "; {0,2}(Mini-3iX)(?: Build|\\) AppleWebKit)",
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
        index: 4032usize,
        id: "f44eec658499f8f5",
        pattern: "; {0,2}(PAD1016)(?: Build|\\) AppleWebKit)",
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
        index: 4039usize,
        id: "f9d8181fa1d24f71",
        pattern: "; {0,2}(PlayBook)(?: Build|\\) AppleWebKit)",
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
        index: 4003usize,
        id: "52a3bf9d9b0c4183",
        pattern: "; {0,2}(MS[45][0-9]{3}|MID0[568][NS]?|MID[1-9]|MID[78]0[1-9]|MID970[1-9]|MID100[1-9])(?: Build|\\) AppleWebKit)",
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
        index: 3751usize,
        id: "b29bf2671552f28d",
        pattern: "; ?(Cloud[ _]Z5|z1000|Z99 2G|z99|z930|z999|z990|z909|Z919|z900)(?: Build|\\) AppleWebKit)",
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
        index: 3881usize,
        id: "61de9db413770ed3",
        pattern: "; {0,2}(ALLVIEW[ _]?|Allview[ _]?|)(AX1_Shine|AX2_Frenzy)(?: Build|\\) AppleWebKit)",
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
        index: 3873usize,
        id: "9c35f9bb74dbd7a4",
        pattern: "; {0,2}(A502\\+?|A936|A603|X1|X2)(?: Build|\\) AppleWebKit)",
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
        index: 4011usize,
        id: "4395206bffa75d2d",
        pattern: "; {0,2}(Motoroi ?x|Droid X|DROIDX) Build",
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
    fn setup_rust_3648fe61a7e640c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3648FE61A7E640C0,
        GROUP_NAME,
        "count_rust_0_2_isw11m_build_3648fe61a7e640c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3648fe61a7e640c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3648fe61a7e640c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3648fe61a7e640c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3648fe61a7e640c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3648fe61a7e640c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3648fe61a7e640c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3648fe61a7e640c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3648fe61a7e640c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3648fe61a7e640c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3648fe61a7e640c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3648fe61a7e640c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3648fe61a7e640c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3648fe61a7e640c0)]
    fn rust_3648fe61a7e640c0(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3648fe61a7e640c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3648fe61a7e640c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3648FE61A7E640C0,
        GROUP_NAME,
        "count_rust_0_2_isw11m_build_3648fe61a7e640c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3648fe61a7e640c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3648fe61a7e640c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3648fe61a7e640c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3648fe61a7e640c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3648fe61a7e640c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3648fe61a7e640c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3648fe61a7e640c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3648fe61a7e640c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3648fe61a7e640c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3648fe61a7e640c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3648fe61a7e640c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3648fe61a7e640c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3648fe61a7e640c0)]
    fn reference_3648fe61a7e640c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3648fe61a7e640c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a19f5eba0f35e00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A19F5EBA0F35E00,
        GROUP_NAME,
        "count_rust_0_2_is12m_build_3a19f5eba0f35e00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a19f5eba0f35e00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a19f5eba0f35e00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a19f5eba0f35e00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a19f5eba0f35e00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a19f5eba0f35e00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a19f5eba0f35e00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a19f5eba0f35e00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a19f5eba0f35e00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a19f5eba0f35e00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a19f5eba0f35e00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a19f5eba0f35e00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a19f5eba0f35e00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a19f5eba0f35e00)]
    fn rust_3a19f5eba0f35e00(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a19f5eba0f35e00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a19f5eba0f35e00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A19F5EBA0F35E00,
        GROUP_NAME,
        "count_rust_0_2_is12m_build_3a19f5eba0f35e00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a19f5eba0f35e00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a19f5eba0f35e00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a19f5eba0f35e00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a19f5eba0f35e00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a19f5eba0f35e00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a19f5eba0f35e00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a19f5eba0f35e00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a19f5eba0f35e00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a19f5eba0f35e00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a19f5eba0f35e00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a19f5eba0f35e00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a19f5eba0f35e00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a19f5eba0f35e00)]
    fn reference_3a19f5eba0f35e00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a19f5eba0f35e00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a7ed1f3b862fa7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A7ED1F3B862FA7D,
        GROUP_NAME,
        "count_rust_0_2_lt_na7_3a7ed1f3b862fa7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a7ed1f3b862fa7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a7ed1f3b862fa7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a7ed1f3b862fa7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a7ed1f3b862fa7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a7ed1f3b862fa7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a7ed1f3b862fa7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a7ed1f3b862fa7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a7ed1f3b862fa7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a7ed1f3b862fa7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a7ed1f3b862fa7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a7ed1f3b862fa7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a7ed1f3b862fa7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a7ed1f3b862fa7d)]
    fn rust_3a7ed1f3b862fa7d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a7ed1f3b862fa7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a7ed1f3b862fa7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A7ED1F3B862FA7D,
        GROUP_NAME,
        "count_rust_0_2_lt_na7_3a7ed1f3b862fa7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a7ed1f3b862fa7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a7ed1f3b862fa7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a7ed1f3b862fa7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a7ed1f3b862fa7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a7ed1f3b862fa7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a7ed1f3b862fa7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a7ed1f3b862fa7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a7ed1f3b862fa7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a7ed1f3b862fa7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a7ed1f3b862fa7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a7ed1f3b862fa7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a7ed1f3b862fa7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a7ed1f3b862fa7d)]
    fn reference_3a7ed1f3b862fa7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a7ed1f3b862fa7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_423fdb9ed5a5f165(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_423FDB9ED5A5F165,
        GROUP_NAME,
        "count_rust_0_2_is11s_build_423fdb9ed5a5f165"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_423fdb9ed5a5f165)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_423fdb9ed5a5f165)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_423fdb9ed5a5f165)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_423fdb9ed5a5f165)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_423fdb9ed5a5f165)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_423fdb9ed5a5f165)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_423fdb9ed5a5f165)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_423fdb9ed5a5f165)]
    #[bench::space_run(args = (8usize), setup = setup_rust_423fdb9ed5a5f165)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_423fdb9ed5a5f165)]
    #[bench::alternating(args = (10usize), setup = setup_rust_423fdb9ed5a5f165)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_423fdb9ed5a5f165)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_423fdb9ed5a5f165)]
    fn rust_423fdb9ed5a5f165(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_423fdb9ed5a5f165"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_423fdb9ed5a5f165(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_423FDB9ED5A5F165,
        GROUP_NAME,
        "count_rust_0_2_is11s_build_423fdb9ed5a5f165"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_423fdb9ed5a5f165)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_423fdb9ed5a5f165)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_423fdb9ed5a5f165)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_423fdb9ed5a5f165)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_423fdb9ed5a5f165)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_423fdb9ed5a5f165)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_423fdb9ed5a5f165)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_423fdb9ed5a5f165)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_423fdb9ed5a5f165)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_423fdb9ed5a5f165)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_423fdb9ed5a5f165)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_423fdb9ed5a5f165)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_423fdb9ed5a5f165)]
    fn reference_423fdb9ed5a5f165(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_423fdb9ed5a5f165"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44f9277bded53576(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44F9277BDED53576,
        GROUP_NAME,
        "count_rust_0_2_is11n_build_44f9277bded53576"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44f9277bded53576)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44f9277bded53576)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44f9277bded53576)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44f9277bded53576)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44f9277bded53576)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44f9277bded53576)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44f9277bded53576)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44f9277bded53576)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44f9277bded53576)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44f9277bded53576)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44f9277bded53576)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44f9277bded53576)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44f9277bded53576)]
    fn rust_44f9277bded53576(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44f9277bded53576"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44f9277bded53576(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44F9277BDED53576,
        GROUP_NAME,
        "count_rust_0_2_is11n_build_44f9277bded53576"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44f9277bded53576)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44f9277bded53576)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44f9277bded53576)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44f9277bded53576)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44f9277bded53576)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44f9277bded53576)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44f9277bded53576)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44f9277bded53576)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44f9277bded53576)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44f9277bded53576)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44f9277bded53576)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44f9277bded53576)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44f9277bded53576)]
    fn reference_44f9277bded53576(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44f9277bded53576"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e31fb67859f6459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E31FB67859F6459,
        GROUP_NAME,
        "count_rust_0_2_isw11ht_build_4e31fb67859f6459"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e31fb67859f6459)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e31fb67859f6459)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e31fb67859f6459)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e31fb67859f6459)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e31fb67859f6459)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e31fb67859f6459)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e31fb67859f6459)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e31fb67859f6459)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e31fb67859f6459)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e31fb67859f6459)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e31fb67859f6459)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e31fb67859f6459)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e31fb67859f6459)]
    fn rust_4e31fb67859f6459(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e31fb67859f6459"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e31fb67859f6459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E31FB67859F6459,
        GROUP_NAME,
        "count_rust_0_2_isw11ht_build_4e31fb67859f6459"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e31fb67859f6459)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e31fb67859f6459)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e31fb67859f6459)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e31fb67859f6459)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e31fb67859f6459)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e31fb67859f6459)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e31fb67859f6459)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e31fb67859f6459)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e31fb67859f6459)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e31fb67859f6459)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e31fb67859f6459)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e31fb67859f6459)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e31fb67859f6459)]
    fn reference_4e31fb67859f6459(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e31fb67859f6459"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b1ead07f21bd9ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B1EAD07F21BD9EA,
        GROUP_NAME,
        "count_rust_0_2_tab_1012_5b1ead07f21bd9ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b1ead07f21bd9ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b1ead07f21bd9ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b1ead07f21bd9ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b1ead07f21bd9ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b1ead07f21bd9ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b1ead07f21bd9ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b1ead07f21bd9ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b1ead07f21bd9ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b1ead07f21bd9ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b1ead07f21bd9ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b1ead07f21bd9ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b1ead07f21bd9ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b1ead07f21bd9ea)]
    fn rust_5b1ead07f21bd9ea(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b1ead07f21bd9ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b1ead07f21bd9ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B1EAD07F21BD9EA,
        GROUP_NAME,
        "count_rust_0_2_tab_1012_5b1ead07f21bd9ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b1ead07f21bd9ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b1ead07f21bd9ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b1ead07f21bd9ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b1ead07f21bd9ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b1ead07f21bd9ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b1ead07f21bd9ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b1ead07f21bd9ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b1ead07f21bd9ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b1ead07f21bd9ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b1ead07f21bd9ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b1ead07f21bd9ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b1ead07f21bd9ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b1ead07f21bd9ea)]
    fn reference_5b1ead07f21bd9ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b1ead07f21bd9ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_638c56f34e7d00bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_638C56F34E7D00BD,
        GROUP_NAME,
        "count_rust_0_2_a1601_build_638c56f34e7d00bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_638c56f34e7d00bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_638c56f34e7d00bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_638c56f34e7d00bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_638c56f34e7d00bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_638c56f34e7d00bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_638c56f34e7d00bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_638c56f34e7d00bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_638c56f34e7d00bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_638c56f34e7d00bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_638c56f34e7d00bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_638c56f34e7d00bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_638c56f34e7d00bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_638c56f34e7d00bd)]
    fn rust_638c56f34e7d00bd(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_638c56f34e7d00bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_638c56f34e7d00bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_638C56F34E7D00BD,
        GROUP_NAME,
        "count_rust_0_2_a1601_build_638c56f34e7d00bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_638c56f34e7d00bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_638c56f34e7d00bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_638c56f34e7d00bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_638c56f34e7d00bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_638c56f34e7d00bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_638c56f34e7d00bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_638c56f34e7d00bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_638c56f34e7d00bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_638c56f34e7d00bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_638c56f34e7d00bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_638c56f34e7d00bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_638c56f34e7d00bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_638c56f34e7d00bd)]
    fn reference_638c56f34e7d00bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_638c56f34e7d00bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6aed90d219c183ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6AED90D219C183BA,
        GROUP_NAME,
        "count_rust_0_2_g1_build_6aed90d219c183ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6aed90d219c183ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6aed90d219c183ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6aed90d219c183ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6aed90d219c183ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6aed90d219c183ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6aed90d219c183ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6aed90d219c183ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6aed90d219c183ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6aed90d219c183ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6aed90d219c183ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6aed90d219c183ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6aed90d219c183ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6aed90d219c183ba)]
    fn rust_6aed90d219c183ba(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6aed90d219c183ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6aed90d219c183ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6AED90D219C183BA,
        GROUP_NAME,
        "count_rust_0_2_g1_build_6aed90d219c183ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6aed90d219c183ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6aed90d219c183ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6aed90d219c183ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6aed90d219c183ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6aed90d219c183ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6aed90d219c183ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6aed90d219c183ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6aed90d219c183ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6aed90d219c183ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6aed90d219c183ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6aed90d219c183ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6aed90d219c183ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6aed90d219c183ba)]
    fn reference_6aed90d219c183ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6aed90d219c183ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_709d4ff20c56b648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_709D4FF20C56B648,
        GROUP_NAME,
        "count_rust_0_2_ta1013_build_709d4ff20c56b648"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_709d4ff20c56b648)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_709d4ff20c56b648)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_709d4ff20c56b648)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_709d4ff20c56b648)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_709d4ff20c56b648)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_709d4ff20c56b648)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_709d4ff20c56b648)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_709d4ff20c56b648)]
    #[bench::space_run(args = (8usize), setup = setup_rust_709d4ff20c56b648)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_709d4ff20c56b648)]
    #[bench::alternating(args = (10usize), setup = setup_rust_709d4ff20c56b648)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_709d4ff20c56b648)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_709d4ff20c56b648)]
    fn rust_709d4ff20c56b648(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_709d4ff20c56b648"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_709d4ff20c56b648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_709D4FF20C56B648,
        GROUP_NAME,
        "count_rust_0_2_ta1013_build_709d4ff20c56b648"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_709d4ff20c56b648)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_709d4ff20c56b648)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_709d4ff20c56b648)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_709d4ff20c56b648)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_709d4ff20c56b648)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_709d4ff20c56b648)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_709d4ff20c56b648)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_709d4ff20c56b648)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_709d4ff20c56b648)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_709d4ff20c56b648)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_709d4ff20c56b648)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_709d4ff20c56b648)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_709d4ff20c56b648)]
    fn reference_709d4ff20c56b648(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_709d4ff20c56b648"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8110d0ebedc03ac3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8110D0EBEDC03AC3,
        GROUP_NAME,
        "count_rust_0_2_ht_03a_8110d0ebedc03ac3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8110d0ebedc03ac3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8110d0ebedc03ac3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8110d0ebedc03ac3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8110d0ebedc03ac3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8110d0ebedc03ac3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8110d0ebedc03ac3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8110d0ebedc03ac3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8110d0ebedc03ac3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8110d0ebedc03ac3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8110d0ebedc03ac3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8110d0ebedc03ac3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8110d0ebedc03ac3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8110d0ebedc03ac3)]
    fn rust_8110d0ebedc03ac3(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8110d0ebedc03ac3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8110d0ebedc03ac3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8110D0EBEDC03AC3,
        GROUP_NAME,
        "count_rust_0_2_ht_03a_8110d0ebedc03ac3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8110d0ebedc03ac3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8110d0ebedc03ac3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8110d0ebedc03ac3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8110d0ebedc03ac3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8110d0ebedc03ac3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8110d0ebedc03ac3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8110d0ebedc03ac3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8110d0ebedc03ac3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8110d0ebedc03ac3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8110d0ebedc03ac3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8110d0ebedc03ac3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8110d0ebedc03ac3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8110d0ebedc03ac3)]
    fn reference_8110d0ebedc03ac3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8110d0ebedc03ac3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86480705fede1621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86480705FEDE1621,
        GROUP_NAME,
        "count_rust_0_2_isw11f_build_86480705fede1621"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86480705fede1621)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86480705fede1621)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86480705fede1621)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86480705fede1621)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86480705fede1621)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86480705fede1621)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86480705fede1621)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86480705fede1621)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86480705fede1621)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86480705fede1621)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86480705fede1621)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86480705fede1621)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86480705fede1621)]
    fn rust_86480705fede1621(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86480705fede1621"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86480705fede1621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86480705FEDE1621,
        GROUP_NAME,
        "count_rust_0_2_isw11f_build_86480705fede1621"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86480705fede1621)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86480705fede1621)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86480705fede1621)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86480705fede1621)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86480705fede1621)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86480705fede1621)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86480705fede1621)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86480705fede1621)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86480705fede1621)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86480705fede1621)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86480705fede1621)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86480705fede1621)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86480705fede1621)]
    fn reference_86480705fede1621(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86480705fede1621"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_882787778f19b62b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_882787778F19B62B,
        GROUP_NAME,
        "count_rust_0_2_isw11sc_build_882787778f19b62b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_882787778f19b62b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_882787778f19b62b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_882787778f19b62b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_882787778f19b62b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_882787778f19b62b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_882787778f19b62b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_882787778f19b62b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_882787778f19b62b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_882787778f19b62b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_882787778f19b62b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_882787778f19b62b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_882787778f19b62b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_882787778f19b62b)]
    fn rust_882787778f19b62b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_882787778f19b62b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_882787778f19b62b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_882787778F19B62B,
        GROUP_NAME,
        "count_rust_0_2_isw11sc_build_882787778f19b62b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_882787778f19b62b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_882787778f19b62b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_882787778f19b62b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_882787778f19b62b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_882787778f19b62b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_882787778f19b62b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_882787778f19b62b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_882787778f19b62b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_882787778f19b62b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_882787778f19b62b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_882787778f19b62b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_882787778f19b62b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_882787778f19b62b)]
    fn reference_882787778f19b62b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_882787778f19b62b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c99eb496a812931(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C99EB496A812931,
        GROUP_NAME,
        "count_rust_0_2_001dl_build_8c99eb496a812931"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c99eb496a812931)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c99eb496a812931)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c99eb496a812931)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c99eb496a812931)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c99eb496a812931)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c99eb496a812931)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c99eb496a812931)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c99eb496a812931)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c99eb496a812931)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c99eb496a812931)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c99eb496a812931)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c99eb496a812931)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c99eb496a812931)]
    fn rust_8c99eb496a812931(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c99eb496a812931"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c99eb496a812931(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C99EB496A812931,
        GROUP_NAME,
        "count_rust_0_2_001dl_build_8c99eb496a812931"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c99eb496a812931)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c99eb496a812931)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c99eb496a812931)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c99eb496a812931)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c99eb496a812931)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c99eb496a812931)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c99eb496a812931)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c99eb496a812931)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c99eb496a812931)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c99eb496a812931)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c99eb496a812931)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c99eb496a812931)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c99eb496a812931)]
    fn reference_8c99eb496a812931(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c99eb496a812931"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_975062b27b2ddbe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_975062B27B2DDBE6,
        GROUP_NAME,
        "count_rust_0_2_a13_mid_975062b27b2ddbe6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_975062b27b2ddbe6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_975062b27b2ddbe6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_975062b27b2ddbe6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_975062b27b2ddbe6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_975062b27b2ddbe6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_975062b27b2ddbe6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_975062b27b2ddbe6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_975062b27b2ddbe6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_975062b27b2ddbe6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_975062b27b2ddbe6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_975062b27b2ddbe6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_975062b27b2ddbe6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_975062b27b2ddbe6)]
    fn rust_975062b27b2ddbe6(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_975062b27b2ddbe6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_975062b27b2ddbe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_975062B27B2DDBE6,
        GROUP_NAME,
        "count_rust_0_2_a13_mid_975062b27b2ddbe6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_975062b27b2ddbe6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_975062b27b2ddbe6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_975062b27b2ddbe6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_975062b27b2ddbe6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_975062b27b2ddbe6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_975062b27b2ddbe6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_975062b27b2ddbe6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_975062b27b2ddbe6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_975062b27b2ddbe6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_975062b27b2ddbe6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_975062b27b2ddbe6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_975062b27b2ddbe6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_975062b27b2ddbe6)]
    fn reference_975062b27b2ddbe6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_975062b27b2ddbe6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a695f67f8b21c4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A695F67F8B21C4C,
        GROUP_NAME,
        "count_rust_0_2_bobby_build_9a695f67f8b21c4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a695f67f8b21c4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a695f67f8b21c4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a695f67f8b21c4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a695f67f8b21c4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a695f67f8b21c4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a695f67f8b21c4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a695f67f8b21c4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a695f67f8b21c4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a695f67f8b21c4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a695f67f8b21c4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a695f67f8b21c4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a695f67f8b21c4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a695f67f8b21c4c)]
    fn rust_9a695f67f8b21c4c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a695f67f8b21c4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a695f67f8b21c4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A695F67F8B21C4C,
        GROUP_NAME,
        "count_rust_0_2_bobby_build_9a695f67f8b21c4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a695f67f8b21c4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a695f67f8b21c4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a695f67f8b21c4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a695f67f8b21c4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a695f67f8b21c4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a695f67f8b21c4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a695f67f8b21c4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a695f67f8b21c4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a695f67f8b21c4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a695f67f8b21c4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a695f67f8b21c4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a695f67f8b21c4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a695f67f8b21c4c)]
    fn reference_9a695f67f8b21c4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a695f67f8b21c4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3f35d60dbb47e83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3F35D60DBB47E83,
        GROUP_NAME,
        "count_rust_0_2_isw13ht_build_a3f35d60dbb47e83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3f35d60dbb47e83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3f35d60dbb47e83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3f35d60dbb47e83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3f35d60dbb47e83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3f35d60dbb47e83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3f35d60dbb47e83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3f35d60dbb47e83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3f35d60dbb47e83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3f35d60dbb47e83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3f35d60dbb47e83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3f35d60dbb47e83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3f35d60dbb47e83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3f35d60dbb47e83)]
    fn rust_a3f35d60dbb47e83(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3f35d60dbb47e83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3f35d60dbb47e83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3F35D60DBB47E83,
        GROUP_NAME,
        "count_rust_0_2_isw13ht_build_a3f35d60dbb47e83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3f35d60dbb47e83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3f35d60dbb47e83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3f35d60dbb47e83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3f35d60dbb47e83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3f35d60dbb47e83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3f35d60dbb47e83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3f35d60dbb47e83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3f35d60dbb47e83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3f35d60dbb47e83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3f35d60dbb47e83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3f35d60dbb47e83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3f35d60dbb47e83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3f35d60dbb47e83)]
    fn reference_a3f35d60dbb47e83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3f35d60dbb47e83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6b3d638b3b4c78a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6B3D638B3B4C78A,
        GROUP_NAME,
        "count_rust_0_2_nw_z1000series_a6b3d638b3b4c78a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6b3d638b3b4c78a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6b3d638b3b4c78a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6b3d638b3b4c78a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6b3d638b3b4c78a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6b3d638b3b4c78a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6b3d638b3b4c78a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6b3d638b3b4c78a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6b3d638b3b4c78a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6b3d638b3b4c78a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6b3d638b3b4c78a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6b3d638b3b4c78a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6b3d638b3b4c78a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6b3d638b3b4c78a)]
    fn rust_a6b3d638b3b4c78a(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6b3d638b3b4c78a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6b3d638b3b4c78a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6B3D638B3B4C78A,
        GROUP_NAME,
        "count_rust_0_2_nw_z1000series_a6b3d638b3b4c78a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6b3d638b3b4c78a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6b3d638b3b4c78a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6b3d638b3b4c78a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6b3d638b3b4c78a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6b3d638b3b4c78a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6b3d638b3b4c78a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6b3d638b3b4c78a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6b3d638b3b4c78a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6b3d638b3b4c78a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6b3d638b3b4c78a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6b3d638b3b4c78a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6b3d638b3b4c78a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6b3d638b3b4c78a)]
    fn reference_a6b3d638b3b4c78a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6b3d638b3b4c78a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b290273678980754(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B290273678980754,
        GROUP_NAME,
        "count_rust_0_2_is11ca_build_b290273678980754"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b290273678980754)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b290273678980754)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b290273678980754)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b290273678980754)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b290273678980754)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b290273678980754)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b290273678980754)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b290273678980754)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b290273678980754)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b290273678980754)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b290273678980754)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b290273678980754)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b290273678980754)]
    fn rust_b290273678980754(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b290273678980754"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b290273678980754(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B290273678980754,
        GROUP_NAME,
        "count_rust_0_2_is11ca_build_b290273678980754"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b290273678980754)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b290273678980754)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b290273678980754)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b290273678980754)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b290273678980754)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b290273678980754)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b290273678980754)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b290273678980754)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b290273678980754)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b290273678980754)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b290273678980754)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b290273678980754)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b290273678980754)]
    fn reference_b290273678980754(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b290273678980754"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd37a281296f8198(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD37A281296F8198,
        GROUP_NAME,
        "count_rust_0_2_isw12ht_build_bd37a281296f8198"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd37a281296f8198)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd37a281296f8198)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd37a281296f8198)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd37a281296f8198)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd37a281296f8198)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd37a281296f8198)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd37a281296f8198)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd37a281296f8198)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd37a281296f8198)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd37a281296f8198)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd37a281296f8198)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd37a281296f8198)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd37a281296f8198)]
    fn rust_bd37a281296f8198(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd37a281296f8198"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd37a281296f8198(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD37A281296F8198,
        GROUP_NAME,
        "count_rust_0_2_isw12ht_build_bd37a281296f8198"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd37a281296f8198)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd37a281296f8198)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd37a281296f8198)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd37a281296f8198)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd37a281296f8198)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd37a281296f8198)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd37a281296f8198)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd37a281296f8198)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd37a281296f8198)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd37a281296f8198)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd37a281296f8198)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd37a281296f8198)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd37a281296f8198)]
    fn reference_bd37a281296f8198(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd37a281296f8198"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bff1d871b4a6b7f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BFF1D871B4A6B7F5,
        GROUP_NAME,
        "count_rust_0_2_is11lg_build_bff1d871b4a6b7f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bff1d871b4a6b7f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bff1d871b4a6b7f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bff1d871b4a6b7f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bff1d871b4a6b7f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bff1d871b4a6b7f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bff1d871b4a6b7f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bff1d871b4a6b7f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bff1d871b4a6b7f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bff1d871b4a6b7f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bff1d871b4a6b7f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bff1d871b4a6b7f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bff1d871b4a6b7f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bff1d871b4a6b7f5)]
    fn rust_bff1d871b4a6b7f5(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bff1d871b4a6b7f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bff1d871b4a6b7f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFF1D871B4A6B7F5,
        GROUP_NAME,
        "count_rust_0_2_is11lg_build_bff1d871b4a6b7f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bff1d871b4a6b7f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bff1d871b4a6b7f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bff1d871b4a6b7f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bff1d871b4a6b7f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bff1d871b4a6b7f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bff1d871b4a6b7f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bff1d871b4a6b7f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bff1d871b4a6b7f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bff1d871b4a6b7f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bff1d871b4a6b7f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bff1d871b4a6b7f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bff1d871b4a6b7f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bff1d871b4a6b7f5)]
    fn reference_bff1d871b4a6b7f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bff1d871b4a6b7f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c52fe8678276bacf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C52FE8678276BACF,
        GROUP_NAME,
        "count_rust_0_2_sx7_pearl_c52fe8678276bacf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c52fe8678276bacf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c52fe8678276bacf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c52fe8678276bacf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c52fe8678276bacf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c52fe8678276bacf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c52fe8678276bacf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c52fe8678276bacf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c52fe8678276bacf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c52fe8678276bacf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c52fe8678276bacf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c52fe8678276bacf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c52fe8678276bacf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c52fe8678276bacf)]
    fn rust_c52fe8678276bacf(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c52fe8678276bacf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c52fe8678276bacf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C52FE8678276BACF,
        GROUP_NAME,
        "count_rust_0_2_sx7_pearl_c52fe8678276bacf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c52fe8678276bacf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c52fe8678276bacf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c52fe8678276bacf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c52fe8678276bacf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c52fe8678276bacf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c52fe8678276bacf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c52fe8678276bacf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c52fe8678276bacf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c52fe8678276bacf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c52fe8678276bacf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c52fe8678276bacf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c52fe8678276bacf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c52fe8678276bacf)]
    fn reference_c52fe8678276bacf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c52fe8678276bacf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5787cfb6689323a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5787CFB6689323A,
        GROUP_NAME,
        "count_rust_0_2_isw11k_build_d5787cfb6689323a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5787cfb6689323a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5787cfb6689323a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5787cfb6689323a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5787cfb6689323a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5787cfb6689323a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5787cfb6689323a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5787cfb6689323a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5787cfb6689323a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5787cfb6689323a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5787cfb6689323a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5787cfb6689323a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5787cfb6689323a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5787cfb6689323a)]
    fn rust_d5787cfb6689323a(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5787cfb6689323a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5787cfb6689323a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5787CFB6689323A,
        GROUP_NAME,
        "count_rust_0_2_isw11k_build_d5787cfb6689323a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5787cfb6689323a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5787cfb6689323a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5787cfb6689323a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5787cfb6689323a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5787cfb6689323a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5787cfb6689323a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5787cfb6689323a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5787cfb6689323a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5787cfb6689323a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5787cfb6689323a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5787cfb6689323a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5787cfb6689323a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5787cfb6689323a)]
    fn reference_d5787cfb6689323a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5787cfb6689323a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8378e7c7b671fb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8378E7C7B671FB2,
        GROUP_NAME,
        "count_rust_0_2_is04_build_d8378e7c7b671fb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8378e7c7b671fb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8378e7c7b671fb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8378e7c7b671fb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8378e7c7b671fb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8378e7c7b671fb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8378e7c7b671fb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8378e7c7b671fb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8378e7c7b671fb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8378e7c7b671fb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8378e7c7b671fb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8378e7c7b671fb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8378e7c7b671fb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8378e7c7b671fb2)]
    fn rust_d8378e7c7b671fb2(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8378e7c7b671fb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8378e7c7b671fb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8378E7C7B671FB2,
        GROUP_NAME,
        "count_rust_0_2_is04_build_d8378e7c7b671fb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8378e7c7b671fb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8378e7c7b671fb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8378e7c7b671fb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8378e7c7b671fb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8378e7c7b671fb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8378e7c7b671fb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8378e7c7b671fb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8378e7c7b671fb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8378e7c7b671fb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8378e7c7b671fb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8378e7c7b671fb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8378e7c7b671fb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8378e7c7b671fb2)]
    fn reference_d8378e7c7b671fb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8378e7c7b671fb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9724ce10f7a6b68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9724CE10F7A6B68,
        GROUP_NAME,
        "count_rust_0_2_mini_3ix_e9724ce10f7a6b68"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9724ce10f7a6b68)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9724ce10f7a6b68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9724ce10f7a6b68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9724ce10f7a6b68)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9724ce10f7a6b68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9724ce10f7a6b68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9724ce10f7a6b68)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9724ce10f7a6b68)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9724ce10f7a6b68)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9724ce10f7a6b68)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9724ce10f7a6b68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9724ce10f7a6b68)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9724ce10f7a6b68)]
    fn rust_e9724ce10f7a6b68(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9724ce10f7a6b68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9724ce10f7a6b68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9724CE10F7A6B68,
        GROUP_NAME,
        "count_rust_0_2_mini_3ix_e9724ce10f7a6b68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9724ce10f7a6b68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9724ce10f7a6b68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9724ce10f7a6b68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9724ce10f7a6b68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9724ce10f7a6b68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9724ce10f7a6b68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9724ce10f7a6b68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9724ce10f7a6b68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9724ce10f7a6b68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9724ce10f7a6b68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9724ce10f7a6b68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9724ce10f7a6b68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9724ce10f7a6b68)]
    fn reference_e9724ce10f7a6b68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9724ce10f7a6b68"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f44eec658499f8f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F44EEC658499F8F5,
        GROUP_NAME,
        "count_rust_0_2_pad1016_build_f44eec658499f8f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f44eec658499f8f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f44eec658499f8f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f44eec658499f8f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f44eec658499f8f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f44eec658499f8f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f44eec658499f8f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f44eec658499f8f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f44eec658499f8f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f44eec658499f8f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f44eec658499f8f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f44eec658499f8f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f44eec658499f8f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f44eec658499f8f5)]
    fn rust_f44eec658499f8f5(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f44eec658499f8f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f44eec658499f8f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F44EEC658499F8F5,
        GROUP_NAME,
        "count_rust_0_2_pad1016_build_f44eec658499f8f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f44eec658499f8f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f44eec658499f8f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f44eec658499f8f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f44eec658499f8f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f44eec658499f8f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f44eec658499f8f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f44eec658499f8f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f44eec658499f8f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f44eec658499f8f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f44eec658499f8f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f44eec658499f8f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f44eec658499f8f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f44eec658499f8f5)]
    fn reference_f44eec658499f8f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f44eec658499f8f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9d8181fa1d24f71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9D8181FA1D24F71,
        GROUP_NAME,
        "count_rust_0_2_playbook_build_f9d8181fa1d24f71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9d8181fa1d24f71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9d8181fa1d24f71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9d8181fa1d24f71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9d8181fa1d24f71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9d8181fa1d24f71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9d8181fa1d24f71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9d8181fa1d24f71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9d8181fa1d24f71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9d8181fa1d24f71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9d8181fa1d24f71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9d8181fa1d24f71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9d8181fa1d24f71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9d8181fa1d24f71)]
    fn rust_f9d8181fa1d24f71(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9d8181fa1d24f71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9d8181fa1d24f71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9D8181FA1D24F71,
        GROUP_NAME,
        "count_rust_0_2_playbook_build_f9d8181fa1d24f71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9d8181fa1d24f71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9d8181fa1d24f71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9d8181fa1d24f71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9d8181fa1d24f71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9d8181fa1d24f71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9d8181fa1d24f71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9d8181fa1d24f71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9d8181fa1d24f71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9d8181fa1d24f71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9d8181fa1d24f71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9d8181fa1d24f71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9d8181fa1d24f71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9d8181fa1d24f71)]
    fn reference_f9d8181fa1d24f71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9d8181fa1d24f71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52a3bf9d9b0c4183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52A3BF9D9B0C4183,
        GROUP_NAME,
        "count_pcre_0_2_ms_45_52a3bf9d9b0c4183"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52a3bf9d9b0c4183)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52a3bf9d9b0c4183)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52a3bf9d9b0c4183)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52a3bf9d9b0c4183)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52a3bf9d9b0c4183)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52a3bf9d9b0c4183)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52a3bf9d9b0c4183)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52a3bf9d9b0c4183)]
    #[bench::space_run(args = (8usize), setup = setup_native_52a3bf9d9b0c4183)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52a3bf9d9b0c4183)]
    #[bench::alternating(args = (10usize), setup = setup_native_52a3bf9d9b0c4183)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52a3bf9d9b0c4183)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52a3bf9d9b0c4183)]
    fn native_52a3bf9d9b0c4183(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52a3bf9d9b0c4183"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52a3bf9d9b0c4183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52A3BF9D9B0C4183,
        GROUP_NAME,
        "count_rust_0_2_ms_45_52a3bf9d9b0c4183"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52a3bf9d9b0c4183)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52a3bf9d9b0c4183)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52a3bf9d9b0c4183)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52a3bf9d9b0c4183)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52a3bf9d9b0c4183)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52a3bf9d9b0c4183)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52a3bf9d9b0c4183)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52a3bf9d9b0c4183)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52a3bf9d9b0c4183)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52a3bf9d9b0c4183)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52a3bf9d9b0c4183)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52a3bf9d9b0c4183)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52a3bf9d9b0c4183)]
    fn rust_52a3bf9d9b0c4183(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52a3bf9d9b0c4183"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52a3bf9d9b0c4183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52A3BF9D9B0C4183,
        GROUP_NAME,
        "count_rust_0_2_ms_45_52a3bf9d9b0c4183"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52a3bf9d9b0c4183)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52a3bf9d9b0c4183)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52a3bf9d9b0c4183)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52a3bf9d9b0c4183)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52a3bf9d9b0c4183)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52a3bf9d9b0c4183)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52a3bf9d9b0c4183)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52a3bf9d9b0c4183)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52a3bf9d9b0c4183)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52a3bf9d9b0c4183)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52a3bf9d9b0c4183)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52a3bf9d9b0c4183)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52a3bf9d9b0c4183)]
    fn reference_52a3bf9d9b0c4183(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52a3bf9d9b0c4183"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b29bf2671552f28d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B29BF2671552F28D,
        GROUP_NAME,
        "count_pcre_cloud_z5_z1000_z99_b29bf2671552f28d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b29bf2671552f28d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b29bf2671552f28d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b29bf2671552f28d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b29bf2671552f28d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b29bf2671552f28d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b29bf2671552f28d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b29bf2671552f28d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b29bf2671552f28d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b29bf2671552f28d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b29bf2671552f28d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b29bf2671552f28d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b29bf2671552f28d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b29bf2671552f28d)]
    fn native_b29bf2671552f28d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b29bf2671552f28d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b29bf2671552f28d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B29BF2671552F28D,
        GROUP_NAME,
        "count_rust_cloud_z5_z1000_z99_b29bf2671552f28d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b29bf2671552f28d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b29bf2671552f28d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b29bf2671552f28d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b29bf2671552f28d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b29bf2671552f28d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b29bf2671552f28d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b29bf2671552f28d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b29bf2671552f28d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b29bf2671552f28d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b29bf2671552f28d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b29bf2671552f28d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b29bf2671552f28d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b29bf2671552f28d)]
    fn rust_b29bf2671552f28d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b29bf2671552f28d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b29bf2671552f28d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B29BF2671552F28D,
        GROUP_NAME,
        "count_rust_cloud_z5_z1000_z99_b29bf2671552f28d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b29bf2671552f28d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b29bf2671552f28d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b29bf2671552f28d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b29bf2671552f28d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b29bf2671552f28d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b29bf2671552f28d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b29bf2671552f28d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b29bf2671552f28d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b29bf2671552f28d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b29bf2671552f28d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b29bf2671552f28d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b29bf2671552f28d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b29bf2671552f28d)]
    fn reference_b29bf2671552f28d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b29bf2671552f28d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61de9db413770ed3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_61DE9DB413770ED3,
        GROUP_NAME,
        "count_pcre_0_2_allview_allview_61de9db413770ed3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_61de9db413770ed3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61de9db413770ed3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61de9db413770ed3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61de9db413770ed3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61de9db413770ed3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61de9db413770ed3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61de9db413770ed3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61de9db413770ed3)]
    #[bench::space_run(args = (8usize), setup = setup_native_61de9db413770ed3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61de9db413770ed3)]
    #[bench::alternating(args = (10usize), setup = setup_native_61de9db413770ed3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61de9db413770ed3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61de9db413770ed3)]
    fn native_61de9db413770ed3(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61de9db413770ed3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61de9db413770ed3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61DE9DB413770ED3,
        GROUP_NAME,
        "count_rust_0_2_allview_allview_61de9db413770ed3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61de9db413770ed3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61de9db413770ed3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61de9db413770ed3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61de9db413770ed3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61de9db413770ed3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61de9db413770ed3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61de9db413770ed3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61de9db413770ed3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61de9db413770ed3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61de9db413770ed3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61de9db413770ed3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61de9db413770ed3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61de9db413770ed3)]
    fn rust_61de9db413770ed3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61de9db413770ed3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61de9db413770ed3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61DE9DB413770ED3,
        GROUP_NAME,
        "count_rust_0_2_allview_allview_61de9db413770ed3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61de9db413770ed3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61de9db413770ed3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61de9db413770ed3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61de9db413770ed3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61de9db413770ed3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61de9db413770ed3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61de9db413770ed3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61de9db413770ed3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61de9db413770ed3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61de9db413770ed3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61de9db413770ed3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61de9db413770ed3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61de9db413770ed3)]
    fn reference_61de9db413770ed3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61de9db413770ed3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c35f9bb74dbd7a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C35F9BB74DBD7A4,
        GROUP_NAME,
        "count_pcre_0_2_a502_a936_9c35f9bb74dbd7a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c35f9bb74dbd7a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c35f9bb74dbd7a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c35f9bb74dbd7a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c35f9bb74dbd7a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c35f9bb74dbd7a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c35f9bb74dbd7a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c35f9bb74dbd7a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c35f9bb74dbd7a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c35f9bb74dbd7a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c35f9bb74dbd7a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c35f9bb74dbd7a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c35f9bb74dbd7a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c35f9bb74dbd7a4)]
    fn native_9c35f9bb74dbd7a4(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c35f9bb74dbd7a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c35f9bb74dbd7a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C35F9BB74DBD7A4,
        GROUP_NAME,
        "count_rust_0_2_a502_a936_9c35f9bb74dbd7a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c35f9bb74dbd7a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c35f9bb74dbd7a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c35f9bb74dbd7a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c35f9bb74dbd7a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c35f9bb74dbd7a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c35f9bb74dbd7a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c35f9bb74dbd7a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c35f9bb74dbd7a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c35f9bb74dbd7a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c35f9bb74dbd7a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c35f9bb74dbd7a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c35f9bb74dbd7a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c35f9bb74dbd7a4)]
    fn rust_9c35f9bb74dbd7a4(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c35f9bb74dbd7a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c35f9bb74dbd7a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C35F9BB74DBD7A4,
        GROUP_NAME,
        "count_rust_0_2_a502_a936_9c35f9bb74dbd7a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c35f9bb74dbd7a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c35f9bb74dbd7a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c35f9bb74dbd7a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c35f9bb74dbd7a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c35f9bb74dbd7a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c35f9bb74dbd7a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c35f9bb74dbd7a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c35f9bb74dbd7a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c35f9bb74dbd7a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c35f9bb74dbd7a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c35f9bb74dbd7a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c35f9bb74dbd7a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c35f9bb74dbd7a4)]
    fn reference_9c35f9bb74dbd7a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c35f9bb74dbd7a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4395206bffa75d2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4395206BFFA75D2D,
        GROUP_NAME,
        "count_pcre_0_2_motoroi_x_4395206bffa75d2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4395206bffa75d2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4395206bffa75d2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4395206bffa75d2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4395206bffa75d2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4395206bffa75d2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4395206bffa75d2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4395206bffa75d2d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4395206bffa75d2d)]
    #[bench::space_run(args = (8usize), setup = setup_native_4395206bffa75d2d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4395206bffa75d2d)]
    #[bench::alternating(args = (10usize), setup = setup_native_4395206bffa75d2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4395206bffa75d2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4395206bffa75d2d)]
    fn native_4395206bffa75d2d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4395206bffa75d2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4395206bffa75d2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4395206BFFA75D2D,
        GROUP_NAME,
        "count_rust_0_2_motoroi_x_4395206bffa75d2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4395206bffa75d2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4395206bffa75d2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4395206bffa75d2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4395206bffa75d2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4395206bffa75d2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4395206bffa75d2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4395206bffa75d2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4395206bffa75d2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4395206bffa75d2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4395206bffa75d2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4395206bffa75d2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4395206bffa75d2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4395206bffa75d2d)]
    fn rust_4395206bffa75d2d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4395206bffa75d2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4395206bffa75d2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4395206BFFA75D2D,
        GROUP_NAME,
        "count_rust_0_2_motoroi_x_4395206bffa75d2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4395206bffa75d2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4395206bffa75d2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4395206bffa75d2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4395206bffa75d2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4395206bffa75d2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4395206bffa75d2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4395206bffa75d2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4395206bffa75d2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4395206bffa75d2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4395206bffa75d2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4395206bffa75d2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4395206bffa75d2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4395206bffa75d2d)]
    fn reference_4395206bffa75d2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4395206bffa75d2d"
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
                criterion::BenchmarkId::new(RUST_3648FE61A7E640C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3648fe61a7e640c0(regime);
                    bencher.iter(|| rust_3648fe61a7e640c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3648FE61A7E640C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3648fe61a7e640c0(regime);
                    bencher.iter(|| reference_3648fe61a7e640c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A19F5EBA0F35E00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a19f5eba0f35e00(regime);
                    bencher.iter(|| rust_3a19f5eba0f35e00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A19F5EBA0F35E00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a19f5eba0f35e00(regime);
                    bencher.iter(|| reference_3a19f5eba0f35e00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A7ED1F3B862FA7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a7ed1f3b862fa7d(regime);
                    bencher.iter(|| rust_3a7ed1f3b862fa7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A7ED1F3B862FA7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a7ed1f3b862fa7d(regime);
                    bencher.iter(|| reference_3a7ed1f3b862fa7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_423FDB9ED5A5F165.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_423fdb9ed5a5f165(regime);
                    bencher.iter(|| rust_423fdb9ed5a5f165(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_423FDB9ED5A5F165.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_423fdb9ed5a5f165(regime);
                    bencher.iter(|| reference_423fdb9ed5a5f165(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44F9277BDED53576.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44f9277bded53576(regime);
                    bencher.iter(|| rust_44f9277bded53576(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44F9277BDED53576.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44f9277bded53576(regime);
                    bencher.iter(|| reference_44f9277bded53576(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E31FB67859F6459.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e31fb67859f6459(regime);
                    bencher.iter(|| rust_4e31fb67859f6459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E31FB67859F6459.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e31fb67859f6459(regime);
                    bencher.iter(|| reference_4e31fb67859f6459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B1EAD07F21BD9EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b1ead07f21bd9ea(regime);
                    bencher.iter(|| rust_5b1ead07f21bd9ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B1EAD07F21BD9EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b1ead07f21bd9ea(regime);
                    bencher.iter(|| reference_5b1ead07f21bd9ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_638C56F34E7D00BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_638c56f34e7d00bd(regime);
                    bencher.iter(|| rust_638c56f34e7d00bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_638C56F34E7D00BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_638c56f34e7d00bd(regime);
                    bencher.iter(|| reference_638c56f34e7d00bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6AED90D219C183BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6aed90d219c183ba(regime);
                    bencher.iter(|| rust_6aed90d219c183ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6AED90D219C183BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6aed90d219c183ba(regime);
                    bencher.iter(|| reference_6aed90d219c183ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_709D4FF20C56B648.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_709d4ff20c56b648(regime);
                    bencher.iter(|| rust_709d4ff20c56b648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_709D4FF20C56B648.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_709d4ff20c56b648(regime);
                    bencher.iter(|| reference_709d4ff20c56b648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8110D0EBEDC03AC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8110d0ebedc03ac3(regime);
                    bencher.iter(|| rust_8110d0ebedc03ac3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8110D0EBEDC03AC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8110d0ebedc03ac3(regime);
                    bencher.iter(|| reference_8110d0ebedc03ac3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86480705FEDE1621.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86480705fede1621(regime);
                    bencher.iter(|| rust_86480705fede1621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86480705FEDE1621.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86480705fede1621(regime);
                    bencher.iter(|| reference_86480705fede1621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_882787778F19B62B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_882787778f19b62b(regime);
                    bencher.iter(|| rust_882787778f19b62b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_882787778F19B62B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_882787778f19b62b(regime);
                    bencher.iter(|| reference_882787778f19b62b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C99EB496A812931.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c99eb496a812931(regime);
                    bencher.iter(|| rust_8c99eb496a812931(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C99EB496A812931.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c99eb496a812931(regime);
                    bencher.iter(|| reference_8c99eb496a812931(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_975062B27B2DDBE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_975062b27b2ddbe6(regime);
                    bencher.iter(|| rust_975062b27b2ddbe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_975062B27B2DDBE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_975062b27b2ddbe6(regime);
                    bencher.iter(|| reference_975062b27b2ddbe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A695F67F8B21C4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a695f67f8b21c4c(regime);
                    bencher.iter(|| rust_9a695f67f8b21c4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A695F67F8B21C4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a695f67f8b21c4c(regime);
                    bencher.iter(|| reference_9a695f67f8b21c4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3F35D60DBB47E83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3f35d60dbb47e83(regime);
                    bencher.iter(|| rust_a3f35d60dbb47e83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3F35D60DBB47E83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3f35d60dbb47e83(regime);
                    bencher.iter(|| reference_a3f35d60dbb47e83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6B3D638B3B4C78A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6b3d638b3b4c78a(regime);
                    bencher.iter(|| rust_a6b3d638b3b4c78a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6B3D638B3B4C78A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6b3d638b3b4c78a(regime);
                    bencher.iter(|| reference_a6b3d638b3b4c78a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B290273678980754.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b290273678980754(regime);
                    bencher.iter(|| rust_b290273678980754(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B290273678980754.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b290273678980754(regime);
                    bencher.iter(|| reference_b290273678980754(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD37A281296F8198.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd37a281296f8198(regime);
                    bencher.iter(|| rust_bd37a281296f8198(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD37A281296F8198.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd37a281296f8198(regime);
                    bencher.iter(|| reference_bd37a281296f8198(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFF1D871B4A6B7F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bff1d871b4a6b7f5(regime);
                    bencher.iter(|| rust_bff1d871b4a6b7f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFF1D871B4A6B7F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bff1d871b4a6b7f5(regime);
                    bencher.iter(|| reference_bff1d871b4a6b7f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C52FE8678276BACF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c52fe8678276bacf(regime);
                    bencher.iter(|| rust_c52fe8678276bacf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C52FE8678276BACF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c52fe8678276bacf(regime);
                    bencher.iter(|| reference_c52fe8678276bacf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5787CFB6689323A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5787cfb6689323a(regime);
                    bencher.iter(|| rust_d5787cfb6689323a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5787CFB6689323A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5787cfb6689323a(regime);
                    bencher.iter(|| reference_d5787cfb6689323a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8378E7C7B671FB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8378e7c7b671fb2(regime);
                    bencher.iter(|| rust_d8378e7c7b671fb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8378E7C7B671FB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8378e7c7b671fb2(regime);
                    bencher.iter(|| reference_d8378e7c7b671fb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9724CE10F7A6B68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9724ce10f7a6b68(regime);
                    bencher.iter(|| rust_e9724ce10f7a6b68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9724CE10F7A6B68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9724ce10f7a6b68(regime);
                    bencher.iter(|| reference_e9724ce10f7a6b68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F44EEC658499F8F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f44eec658499f8f5(regime);
                    bencher.iter(|| rust_f44eec658499f8f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F44EEC658499F8F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f44eec658499f8f5(regime);
                    bencher.iter(|| reference_f44eec658499f8f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9D8181FA1D24F71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9d8181fa1d24f71(regime);
                    bencher.iter(|| rust_f9d8181fa1d24f71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9D8181FA1D24F71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9d8181fa1d24f71(regime);
                    bencher.iter(|| reference_f9d8181fa1d24f71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52A3BF9D9B0C4183.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52a3bf9d9b0c4183(regime);
                    bencher.iter(|| native_52a3bf9d9b0c4183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52A3BF9D9B0C4183.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52a3bf9d9b0c4183(regime);
                    bencher.iter(|| rust_52a3bf9d9b0c4183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52A3BF9D9B0C4183.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52a3bf9d9b0c4183(regime);
                    bencher.iter(|| reference_52a3bf9d9b0c4183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B29BF2671552F28D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b29bf2671552f28d(regime);
                    bencher.iter(|| native_b29bf2671552f28d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B29BF2671552F28D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b29bf2671552f28d(regime);
                    bencher.iter(|| rust_b29bf2671552f28d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B29BF2671552F28D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b29bf2671552f28d(regime);
                    bencher.iter(|| reference_b29bf2671552f28d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61DE9DB413770ED3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61de9db413770ed3(regime);
                    bencher.iter(|| native_61de9db413770ed3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61DE9DB413770ED3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61de9db413770ed3(regime);
                    bencher.iter(|| rust_61de9db413770ed3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61DE9DB413770ED3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61de9db413770ed3(regime);
                    bencher.iter(|| reference_61de9db413770ed3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C35F9BB74DBD7A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c35f9bb74dbd7a4(regime);
                    bencher.iter(|| native_9c35f9bb74dbd7a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C35F9BB74DBD7A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c35f9bb74dbd7a4(regime);
                    bencher.iter(|| rust_9c35f9bb74dbd7a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C35F9BB74DBD7A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c35f9bb74dbd7a4(regime);
                    bencher.iter(|| reference_9c35f9bb74dbd7a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4395206BFFA75D2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4395206bffa75d2d(regime);
                    bencher.iter(|| native_4395206bffa75d2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4395206BFFA75D2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4395206bffa75d2d(regime);
                    bencher.iter(|| rust_4395206bffa75d2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4395206BFFA75D2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4395206bffa75d2d(regime);
                    bencher.iter(|| reference_4395206bffa75d2d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_3648FE61A7E640C0 , REFERENCE_3648FE61A7E640C0 , RUST_3A19F5EBA0F35E00 , REFERENCE_3A19F5EBA0F35E00 , RUST_3A7ED1F3B862FA7D , REFERENCE_3A7ED1F3B862FA7D , RUST_423FDB9ED5A5F165 , REFERENCE_423FDB9ED5A5F165 , RUST_44F9277BDED53576 , REFERENCE_44F9277BDED53576 , RUST_4E31FB67859F6459 , REFERENCE_4E31FB67859F6459 , RUST_5B1EAD07F21BD9EA , REFERENCE_5B1EAD07F21BD9EA , RUST_638C56F34E7D00BD , REFERENCE_638C56F34E7D00BD , RUST_6AED90D219C183BA , REFERENCE_6AED90D219C183BA , RUST_709D4FF20C56B648 , REFERENCE_709D4FF20C56B648 , RUST_8110D0EBEDC03AC3 , REFERENCE_8110D0EBEDC03AC3 , RUST_86480705FEDE1621 , REFERENCE_86480705FEDE1621 , RUST_882787778F19B62B , REFERENCE_882787778F19B62B , RUST_8C99EB496A812931 , REFERENCE_8C99EB496A812931 , RUST_975062B27B2DDBE6 , REFERENCE_975062B27B2DDBE6 , RUST_9A695F67F8B21C4C , REFERENCE_9A695F67F8B21C4C , RUST_A3F35D60DBB47E83 , REFERENCE_A3F35D60DBB47E83 , RUST_A6B3D638B3B4C78A , REFERENCE_A6B3D638B3B4C78A , RUST_B290273678980754 , REFERENCE_B290273678980754 , RUST_BD37A281296F8198 , REFERENCE_BD37A281296F8198 , RUST_BFF1D871B4A6B7F5 , REFERENCE_BFF1D871B4A6B7F5 , RUST_C52FE8678276BACF , REFERENCE_C52FE8678276BACF , RUST_D5787CFB6689323A , REFERENCE_D5787CFB6689323A , RUST_D8378E7C7B671FB2 , REFERENCE_D8378E7C7B671FB2 , RUST_E9724CE10F7A6B68 , REFERENCE_E9724CE10F7A6B68 , RUST_F44EEC658499F8F5 , REFERENCE_F44EEC658499F8F5 , RUST_F9D8181FA1D24F71 , REFERENCE_F9D8181FA1D24F71 , NATIVE_52A3BF9D9B0C4183 , RUST_52A3BF9D9B0C4183 , REFERENCE_52A3BF9D9B0C4183 , NATIVE_B29BF2671552F28D , RUST_B29BF2671552F28D , REFERENCE_B29BF2671552F28D , NATIVE_61DE9DB413770ED3 , RUST_61DE9DB413770ED3 , REFERENCE_61DE9DB413770ED3 , NATIVE_9C35F9BB74DBD7A4 , RUST_9C35F9BB74DBD7A4 , REFERENCE_9C35F9BB74DBD7A4 , NATIVE_4395206BFFA75D2D , RUST_4395206BFFA75D2D , REFERENCE_4395206BFFA75D2D] , } , } ,);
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
