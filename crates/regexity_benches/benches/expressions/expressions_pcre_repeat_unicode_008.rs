//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_008";
regexity::regex!(
    Native0,
    "(CitizenFX)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(CitizenFX)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(Chesscom-Android)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(Chesscom-Android)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(Viewer)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(Viewer)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(ownCloud-android)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(ownCloud-android)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(Hola)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(Hola)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(OperationsDashboard)-(?:Windows)-(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(OperationsDashboard)-(?:Windows)-(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(JiSu)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(JiSu)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(AppleWebKit)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(AppleWebKit)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(vlc)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(vlc)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(Postbox)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(Postbox)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(Mypal)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(Mypal)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(Instagram) (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(Instagram) (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(OBS)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(OBS)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(AOL) (\\d+)\\.(\\d+); AOLBuild (\\d+)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(AOL) (\\d+)\\.(\\d+); AOLBuild (\\d+)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(Trailer)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(Trailer)/(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+).{0,100} MRCHROME",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+).{0,100} MRCHROME",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)[\\d.]{0,100} Iron[^/]",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)[\\d.]{0,100} Iron[^/]",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(CCleaner)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(CCleaner)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(Snapchat)\\/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(Snapchat)\\/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(bdhonorbrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(bdhonorbrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(Odin)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(Odin)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(115Browser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(115Browser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(CrMo)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(CrMo)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(Norton)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(Norton)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(Atom)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(Atom)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(Crosswalk)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(Crosswalk)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(Avira)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(Avira)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(S40OviBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(S40OviBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(WMPlayer)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(WMPlayer)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(HeyTapBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(HeyTapBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(AOLShield)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(AOLShield)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(SberBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(SberBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1895usize,
        id: "e1dcd8beb4a8fdcd",
        pattern: "(CitizenFX)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1886usize,
        id: "e45ed82173062250",
        pattern: "(Chesscom-Android)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2229usize,
        id: "e7bbe2ce3009d293",
        pattern: "(Viewer)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 3163usize,
        id: "e9dacaf6c97ac218",
        pattern: "(ownCloud-android)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1978usize,
        id: "ee621e7b75422aeb",
        pattern: "(Hola)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2079usize,
        id: "ef6a77efa58b987f",
        pattern: "(OperationsDashboard)-(?:Windows)-(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1996usize,
        id: "f0ffb51a42ec9582",
        pattern: "(JiSu)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1832usize,
        id: "f1ec54ea354e5625",
        pattern: "(AppleWebKit)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 3235usize,
        id: "f21f252303b1e542",
        pattern: "(vlc)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2104usize,
        id: "f28d17db10c4fffe",
        pattern: "(Postbox)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2035usize,
        id: "f58f56e0efb59fea",
        pattern: "(Mypal)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1988usize,
        id: "f6b38761759fc658",
        pattern: "(Instagram) (\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2056usize,
        id: "f74c23f4488e1071",
        pattern: "(OBS)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1807usize,
        id: "f8b8b08cd0f4c441",
        pattern: "(AOL) (\\d+)\\.(\\d+); AOLBuild (\\d+)",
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
        index: 2196usize,
        id: "fc93fe15cf349f6e",
        pattern: "(Trailer)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1888usize,
        id: "f5838e27d09b1743",
        pattern: "(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+).{0,100} MRCHROME",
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
        index: 1889usize,
        id: "50eb85e70c7c542f",
        pattern: "(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)[\\d.]{0,100} Iron[^/]",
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
        index: 1861usize,
        id: "1b2e1c1a63f7f078",
        pattern: "(CCleaner)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2166usize,
        id: "29eaf23f36f87633",
        pattern: "(Snapchat)\\/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 3015usize,
        id: "363ab6409b0572ef",
        pattern: "(bdhonorbrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2068usize,
        id: "37ad5e89cd1e2531",
        pattern: "(Odin)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 751usize,
        id: "513a2fe7db5cab66",
        pattern: "(115Browser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1901usize,
        id: "6a49b764fb259610",
        pattern: "(CrMo)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2052usize,
        id: "6d25077fa41ee6c9",
        pattern: "(Norton)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1837usize,
        id: "79955e52a42513c0",
        pattern: "(Atom)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1905usize,
        id: "7f060a6fe887e2e2",
        pattern: "(Crosswalk)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1841usize,
        id: "8b22a1495081000c",
        pattern: "(Avira)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2144usize,
        id: "a0bf1f841c9fc10a",
        pattern: "(S40OviBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2235usize,
        id: "b90c4206c667d6e8",
        pattern: "(WMPlayer)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1976usize,
        id: "d8d5a63849e9de36",
        pattern: "(HeyTapBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1808usize,
        id: "dc2c681c376d02ae",
        pattern: "(AOLShield)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2155usize,
        id: "de72849331bbb935",
        pattern: "(SberBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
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
    fn setup_native_e1dcd8beb4a8fdcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1DCD8BEB4A8FDCD,
        GROUP_NAME,
        "count_pcre_citizenfx_d_d_d_e1dcd8beb4a8fdcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1dcd8beb4a8fdcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1dcd8beb4a8fdcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1dcd8beb4a8fdcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1dcd8beb4a8fdcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1dcd8beb4a8fdcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1dcd8beb4a8fdcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1dcd8beb4a8fdcd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1dcd8beb4a8fdcd)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1dcd8beb4a8fdcd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1dcd8beb4a8fdcd)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1dcd8beb4a8fdcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1dcd8beb4a8fdcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1dcd8beb4a8fdcd)]
    fn native_e1dcd8beb4a8fdcd(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1dcd8beb4a8fdcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1dcd8beb4a8fdcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1DCD8BEB4A8FDCD,
        GROUP_NAME,
        "count_rust_citizenfx_d_d_d_e1dcd8beb4a8fdcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1dcd8beb4a8fdcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1dcd8beb4a8fdcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1dcd8beb4a8fdcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1dcd8beb4a8fdcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1dcd8beb4a8fdcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1dcd8beb4a8fdcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1dcd8beb4a8fdcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1dcd8beb4a8fdcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1dcd8beb4a8fdcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1dcd8beb4a8fdcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1dcd8beb4a8fdcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1dcd8beb4a8fdcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1dcd8beb4a8fdcd)]
    fn rust_e1dcd8beb4a8fdcd(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1dcd8beb4a8fdcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1dcd8beb4a8fdcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1DCD8BEB4A8FDCD,
        GROUP_NAME,
        "count_rust_citizenfx_d_d_d_e1dcd8beb4a8fdcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1dcd8beb4a8fdcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1dcd8beb4a8fdcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1dcd8beb4a8fdcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1dcd8beb4a8fdcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1dcd8beb4a8fdcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1dcd8beb4a8fdcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1dcd8beb4a8fdcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1dcd8beb4a8fdcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1dcd8beb4a8fdcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1dcd8beb4a8fdcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1dcd8beb4a8fdcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1dcd8beb4a8fdcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1dcd8beb4a8fdcd)]
    fn reference_e1dcd8beb4a8fdcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1dcd8beb4a8fdcd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e45ed82173062250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E45ED82173062250,
        GROUP_NAME,
        "count_pcre_chesscom_android_d_d_e45ed82173062250"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e45ed82173062250)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e45ed82173062250)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e45ed82173062250)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e45ed82173062250)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e45ed82173062250)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e45ed82173062250)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e45ed82173062250)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e45ed82173062250)]
    #[bench::space_run(args = (8usize), setup = setup_native_e45ed82173062250)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e45ed82173062250)]
    #[bench::alternating(args = (10usize), setup = setup_native_e45ed82173062250)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e45ed82173062250)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e45ed82173062250)]
    fn native_e45ed82173062250(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e45ed82173062250"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e45ed82173062250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E45ED82173062250,
        GROUP_NAME,
        "count_rust_chesscom_android_d_d_e45ed82173062250"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e45ed82173062250)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e45ed82173062250)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e45ed82173062250)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e45ed82173062250)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e45ed82173062250)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e45ed82173062250)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e45ed82173062250)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e45ed82173062250)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e45ed82173062250)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e45ed82173062250)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e45ed82173062250)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e45ed82173062250)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e45ed82173062250)]
    fn rust_e45ed82173062250(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e45ed82173062250"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e45ed82173062250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E45ED82173062250,
        GROUP_NAME,
        "count_rust_chesscom_android_d_d_e45ed82173062250"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e45ed82173062250)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e45ed82173062250)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e45ed82173062250)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e45ed82173062250)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e45ed82173062250)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e45ed82173062250)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e45ed82173062250)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e45ed82173062250)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e45ed82173062250)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e45ed82173062250)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e45ed82173062250)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e45ed82173062250)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e45ed82173062250)]
    fn reference_e45ed82173062250(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e45ed82173062250"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7bbe2ce3009d293(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7BBE2CE3009D293,
        GROUP_NAME,
        "count_pcre_viewer_d_d_d_e7bbe2ce3009d293"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7bbe2ce3009d293)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7bbe2ce3009d293)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7bbe2ce3009d293)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7bbe2ce3009d293)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7bbe2ce3009d293)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7bbe2ce3009d293)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7bbe2ce3009d293)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7bbe2ce3009d293)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7bbe2ce3009d293)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7bbe2ce3009d293)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7bbe2ce3009d293)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7bbe2ce3009d293)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7bbe2ce3009d293)]
    fn native_e7bbe2ce3009d293(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7bbe2ce3009d293"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7bbe2ce3009d293(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7BBE2CE3009D293,
        GROUP_NAME,
        "count_rust_viewer_d_d_d_e7bbe2ce3009d293"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7bbe2ce3009d293)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7bbe2ce3009d293)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7bbe2ce3009d293)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7bbe2ce3009d293)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7bbe2ce3009d293)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7bbe2ce3009d293)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7bbe2ce3009d293)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7bbe2ce3009d293)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7bbe2ce3009d293)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7bbe2ce3009d293)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7bbe2ce3009d293)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7bbe2ce3009d293)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7bbe2ce3009d293)]
    fn rust_e7bbe2ce3009d293(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7bbe2ce3009d293"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7bbe2ce3009d293(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7BBE2CE3009D293,
        GROUP_NAME,
        "count_rust_viewer_d_d_d_e7bbe2ce3009d293"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7bbe2ce3009d293)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7bbe2ce3009d293)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7bbe2ce3009d293)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7bbe2ce3009d293)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7bbe2ce3009d293)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7bbe2ce3009d293)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7bbe2ce3009d293)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7bbe2ce3009d293)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7bbe2ce3009d293)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7bbe2ce3009d293)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7bbe2ce3009d293)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7bbe2ce3009d293)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7bbe2ce3009d293)]
    fn reference_e7bbe2ce3009d293(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7bbe2ce3009d293"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9dacaf6c97ac218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9DACAF6C97AC218,
        GROUP_NAME,
        "count_pcre_owncloud_android_d_d_e9dacaf6c97ac218"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9dacaf6c97ac218)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9dacaf6c97ac218)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9dacaf6c97ac218)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9dacaf6c97ac218)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9dacaf6c97ac218)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9dacaf6c97ac218)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9dacaf6c97ac218)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9dacaf6c97ac218)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9dacaf6c97ac218)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9dacaf6c97ac218)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9dacaf6c97ac218)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9dacaf6c97ac218)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9dacaf6c97ac218)]
    fn native_e9dacaf6c97ac218(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9dacaf6c97ac218"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9dacaf6c97ac218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9DACAF6C97AC218,
        GROUP_NAME,
        "count_rust_owncloud_android_d_d_e9dacaf6c97ac218"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9dacaf6c97ac218)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9dacaf6c97ac218)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9dacaf6c97ac218)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9dacaf6c97ac218)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9dacaf6c97ac218)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9dacaf6c97ac218)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9dacaf6c97ac218)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9dacaf6c97ac218)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9dacaf6c97ac218)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9dacaf6c97ac218)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9dacaf6c97ac218)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9dacaf6c97ac218)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9dacaf6c97ac218)]
    fn rust_e9dacaf6c97ac218(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9dacaf6c97ac218"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9dacaf6c97ac218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9DACAF6C97AC218,
        GROUP_NAME,
        "count_rust_owncloud_android_d_d_e9dacaf6c97ac218"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9dacaf6c97ac218)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9dacaf6c97ac218)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9dacaf6c97ac218)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9dacaf6c97ac218)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9dacaf6c97ac218)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9dacaf6c97ac218)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9dacaf6c97ac218)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9dacaf6c97ac218)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9dacaf6c97ac218)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9dacaf6c97ac218)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9dacaf6c97ac218)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9dacaf6c97ac218)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9dacaf6c97ac218)]
    fn reference_e9dacaf6c97ac218(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9dacaf6c97ac218"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee621e7b75422aeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE621E7B75422AEB,
        GROUP_NAME,
        "count_pcre_hola_d_d_d_ee621e7b75422aeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee621e7b75422aeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee621e7b75422aeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee621e7b75422aeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee621e7b75422aeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee621e7b75422aeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee621e7b75422aeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee621e7b75422aeb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee621e7b75422aeb)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee621e7b75422aeb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee621e7b75422aeb)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee621e7b75422aeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee621e7b75422aeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee621e7b75422aeb)]
    fn native_ee621e7b75422aeb(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee621e7b75422aeb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee621e7b75422aeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE621E7B75422AEB,
        GROUP_NAME,
        "count_rust_hola_d_d_d_ee621e7b75422aeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee621e7b75422aeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee621e7b75422aeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee621e7b75422aeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee621e7b75422aeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee621e7b75422aeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee621e7b75422aeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee621e7b75422aeb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee621e7b75422aeb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee621e7b75422aeb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee621e7b75422aeb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee621e7b75422aeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee621e7b75422aeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee621e7b75422aeb)]
    fn rust_ee621e7b75422aeb(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee621e7b75422aeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee621e7b75422aeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE621E7B75422AEB,
        GROUP_NAME,
        "count_rust_hola_d_d_d_ee621e7b75422aeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee621e7b75422aeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee621e7b75422aeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee621e7b75422aeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee621e7b75422aeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee621e7b75422aeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee621e7b75422aeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee621e7b75422aeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee621e7b75422aeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee621e7b75422aeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee621e7b75422aeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee621e7b75422aeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee621e7b75422aeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee621e7b75422aeb)]
    fn reference_ee621e7b75422aeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee621e7b75422aeb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef6a77efa58b987f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF6A77EFA58B987F,
        GROUP_NAME,
        "count_pcre_operationsdashboard_windows_ef6a77efa58b987f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef6a77efa58b987f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef6a77efa58b987f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef6a77efa58b987f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef6a77efa58b987f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef6a77efa58b987f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef6a77efa58b987f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef6a77efa58b987f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef6a77efa58b987f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef6a77efa58b987f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef6a77efa58b987f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef6a77efa58b987f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef6a77efa58b987f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef6a77efa58b987f)]
    fn native_ef6a77efa58b987f(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef6a77efa58b987f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef6a77efa58b987f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF6A77EFA58B987F,
        GROUP_NAME,
        "count_rust_operationsdashboard_windows_ef6a77efa58b987f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef6a77efa58b987f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef6a77efa58b987f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef6a77efa58b987f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef6a77efa58b987f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef6a77efa58b987f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef6a77efa58b987f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef6a77efa58b987f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef6a77efa58b987f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef6a77efa58b987f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef6a77efa58b987f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef6a77efa58b987f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef6a77efa58b987f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef6a77efa58b987f)]
    fn rust_ef6a77efa58b987f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef6a77efa58b987f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef6a77efa58b987f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF6A77EFA58B987F,
        GROUP_NAME,
        "count_rust_operationsdashboard_windows_ef6a77efa58b987f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef6a77efa58b987f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef6a77efa58b987f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef6a77efa58b987f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef6a77efa58b987f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef6a77efa58b987f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef6a77efa58b987f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef6a77efa58b987f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef6a77efa58b987f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef6a77efa58b987f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef6a77efa58b987f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef6a77efa58b987f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef6a77efa58b987f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef6a77efa58b987f)]
    fn reference_ef6a77efa58b987f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef6a77efa58b987f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0ffb51a42ec9582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0FFB51A42EC9582,
        GROUP_NAME,
        "count_pcre_jisu_d_d_d_f0ffb51a42ec9582"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0ffb51a42ec9582)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0ffb51a42ec9582)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0ffb51a42ec9582)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0ffb51a42ec9582)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0ffb51a42ec9582)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0ffb51a42ec9582)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0ffb51a42ec9582)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0ffb51a42ec9582)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0ffb51a42ec9582)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0ffb51a42ec9582)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0ffb51a42ec9582)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0ffb51a42ec9582)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0ffb51a42ec9582)]
    fn native_f0ffb51a42ec9582(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0ffb51a42ec9582"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0ffb51a42ec9582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0FFB51A42EC9582,
        GROUP_NAME,
        "count_rust_jisu_d_d_d_f0ffb51a42ec9582"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0ffb51a42ec9582)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0ffb51a42ec9582)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0ffb51a42ec9582)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0ffb51a42ec9582)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0ffb51a42ec9582)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0ffb51a42ec9582)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0ffb51a42ec9582)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0ffb51a42ec9582)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0ffb51a42ec9582)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0ffb51a42ec9582)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0ffb51a42ec9582)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0ffb51a42ec9582)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0ffb51a42ec9582)]
    fn rust_f0ffb51a42ec9582(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0ffb51a42ec9582"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0ffb51a42ec9582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0FFB51A42EC9582,
        GROUP_NAME,
        "count_rust_jisu_d_d_d_f0ffb51a42ec9582"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0ffb51a42ec9582)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0ffb51a42ec9582)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0ffb51a42ec9582)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0ffb51a42ec9582)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0ffb51a42ec9582)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0ffb51a42ec9582)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0ffb51a42ec9582)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0ffb51a42ec9582)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0ffb51a42ec9582)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0ffb51a42ec9582)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0ffb51a42ec9582)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0ffb51a42ec9582)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0ffb51a42ec9582)]
    fn reference_f0ffb51a42ec9582(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0ffb51a42ec9582"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1ec54ea354e5625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1EC54EA354E5625,
        GROUP_NAME,
        "count_pcre_applewebkit_d_d_d_f1ec54ea354e5625"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1ec54ea354e5625)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1ec54ea354e5625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1ec54ea354e5625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1ec54ea354e5625)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1ec54ea354e5625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1ec54ea354e5625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1ec54ea354e5625)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1ec54ea354e5625)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1ec54ea354e5625)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1ec54ea354e5625)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1ec54ea354e5625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1ec54ea354e5625)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1ec54ea354e5625)]
    fn native_f1ec54ea354e5625(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1ec54ea354e5625"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1ec54ea354e5625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1EC54EA354E5625,
        GROUP_NAME,
        "count_rust_applewebkit_d_d_d_f1ec54ea354e5625"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1ec54ea354e5625)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1ec54ea354e5625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1ec54ea354e5625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1ec54ea354e5625)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1ec54ea354e5625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1ec54ea354e5625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1ec54ea354e5625)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1ec54ea354e5625)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1ec54ea354e5625)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1ec54ea354e5625)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1ec54ea354e5625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1ec54ea354e5625)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1ec54ea354e5625)]
    fn rust_f1ec54ea354e5625(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1ec54ea354e5625"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1ec54ea354e5625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1EC54EA354E5625,
        GROUP_NAME,
        "count_rust_applewebkit_d_d_d_f1ec54ea354e5625"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1ec54ea354e5625)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1ec54ea354e5625)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1ec54ea354e5625)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1ec54ea354e5625)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1ec54ea354e5625)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1ec54ea354e5625)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1ec54ea354e5625)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1ec54ea354e5625)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1ec54ea354e5625)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1ec54ea354e5625)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1ec54ea354e5625)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1ec54ea354e5625)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1ec54ea354e5625)]
    fn reference_f1ec54ea354e5625(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1ec54ea354e5625"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f21f252303b1e542(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F21F252303B1E542,
        GROUP_NAME,
        "count_pcre_vlc_d_d_d_f21f252303b1e542"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f21f252303b1e542)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f21f252303b1e542)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f21f252303b1e542)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f21f252303b1e542)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f21f252303b1e542)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f21f252303b1e542)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f21f252303b1e542)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f21f252303b1e542)]
    #[bench::space_run(args = (8usize), setup = setup_native_f21f252303b1e542)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f21f252303b1e542)]
    #[bench::alternating(args = (10usize), setup = setup_native_f21f252303b1e542)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f21f252303b1e542)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f21f252303b1e542)]
    fn native_f21f252303b1e542(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f21f252303b1e542"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f21f252303b1e542(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F21F252303B1E542,
        GROUP_NAME,
        "count_rust_vlc_d_d_d_f21f252303b1e542"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f21f252303b1e542)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f21f252303b1e542)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f21f252303b1e542)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f21f252303b1e542)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f21f252303b1e542)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f21f252303b1e542)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f21f252303b1e542)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f21f252303b1e542)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f21f252303b1e542)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f21f252303b1e542)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f21f252303b1e542)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f21f252303b1e542)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f21f252303b1e542)]
    fn rust_f21f252303b1e542(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f21f252303b1e542"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f21f252303b1e542(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F21F252303B1E542,
        GROUP_NAME,
        "count_rust_vlc_d_d_d_f21f252303b1e542"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f21f252303b1e542)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f21f252303b1e542)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f21f252303b1e542)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f21f252303b1e542)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f21f252303b1e542)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f21f252303b1e542)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f21f252303b1e542)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f21f252303b1e542)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f21f252303b1e542)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f21f252303b1e542)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f21f252303b1e542)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f21f252303b1e542)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f21f252303b1e542)]
    fn reference_f21f252303b1e542(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f21f252303b1e542"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f28d17db10c4fffe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F28D17DB10C4FFFE,
        GROUP_NAME,
        "count_pcre_postbox_d_d_d_f28d17db10c4fffe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f28d17db10c4fffe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f28d17db10c4fffe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f28d17db10c4fffe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f28d17db10c4fffe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f28d17db10c4fffe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f28d17db10c4fffe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f28d17db10c4fffe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f28d17db10c4fffe)]
    #[bench::space_run(args = (8usize), setup = setup_native_f28d17db10c4fffe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f28d17db10c4fffe)]
    #[bench::alternating(args = (10usize), setup = setup_native_f28d17db10c4fffe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f28d17db10c4fffe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f28d17db10c4fffe)]
    fn native_f28d17db10c4fffe(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f28d17db10c4fffe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f28d17db10c4fffe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F28D17DB10C4FFFE,
        GROUP_NAME,
        "count_rust_postbox_d_d_d_f28d17db10c4fffe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f28d17db10c4fffe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f28d17db10c4fffe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f28d17db10c4fffe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f28d17db10c4fffe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f28d17db10c4fffe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f28d17db10c4fffe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f28d17db10c4fffe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f28d17db10c4fffe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f28d17db10c4fffe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f28d17db10c4fffe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f28d17db10c4fffe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f28d17db10c4fffe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f28d17db10c4fffe)]
    fn rust_f28d17db10c4fffe(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f28d17db10c4fffe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f28d17db10c4fffe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F28D17DB10C4FFFE,
        GROUP_NAME,
        "count_rust_postbox_d_d_d_f28d17db10c4fffe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f28d17db10c4fffe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f28d17db10c4fffe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f28d17db10c4fffe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f28d17db10c4fffe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f28d17db10c4fffe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f28d17db10c4fffe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f28d17db10c4fffe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f28d17db10c4fffe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f28d17db10c4fffe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f28d17db10c4fffe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f28d17db10c4fffe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f28d17db10c4fffe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f28d17db10c4fffe)]
    fn reference_f28d17db10c4fffe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f28d17db10c4fffe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f58f56e0efb59fea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F58F56E0EFB59FEA,
        GROUP_NAME,
        "count_pcre_mypal_d_d_d_f58f56e0efb59fea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f58f56e0efb59fea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f58f56e0efb59fea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f58f56e0efb59fea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f58f56e0efb59fea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f58f56e0efb59fea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f58f56e0efb59fea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f58f56e0efb59fea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f58f56e0efb59fea)]
    #[bench::space_run(args = (8usize), setup = setup_native_f58f56e0efb59fea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f58f56e0efb59fea)]
    #[bench::alternating(args = (10usize), setup = setup_native_f58f56e0efb59fea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f58f56e0efb59fea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f58f56e0efb59fea)]
    fn native_f58f56e0efb59fea(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f58f56e0efb59fea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f58f56e0efb59fea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F58F56E0EFB59FEA,
        GROUP_NAME,
        "count_rust_mypal_d_d_d_f58f56e0efb59fea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f58f56e0efb59fea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f58f56e0efb59fea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f58f56e0efb59fea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f58f56e0efb59fea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f58f56e0efb59fea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f58f56e0efb59fea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f58f56e0efb59fea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f58f56e0efb59fea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f58f56e0efb59fea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f58f56e0efb59fea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f58f56e0efb59fea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f58f56e0efb59fea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f58f56e0efb59fea)]
    fn rust_f58f56e0efb59fea(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f58f56e0efb59fea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f58f56e0efb59fea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F58F56E0EFB59FEA,
        GROUP_NAME,
        "count_rust_mypal_d_d_d_f58f56e0efb59fea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f58f56e0efb59fea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f58f56e0efb59fea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f58f56e0efb59fea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f58f56e0efb59fea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f58f56e0efb59fea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f58f56e0efb59fea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f58f56e0efb59fea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f58f56e0efb59fea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f58f56e0efb59fea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f58f56e0efb59fea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f58f56e0efb59fea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f58f56e0efb59fea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f58f56e0efb59fea)]
    fn reference_f58f56e0efb59fea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f58f56e0efb59fea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6b38761759fc658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6B38761759FC658,
        GROUP_NAME,
        "count_pcre_instagram_d_d_d_f6b38761759fc658"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6b38761759fc658)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6b38761759fc658)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6b38761759fc658)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6b38761759fc658)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6b38761759fc658)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6b38761759fc658)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6b38761759fc658)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6b38761759fc658)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6b38761759fc658)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6b38761759fc658)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6b38761759fc658)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6b38761759fc658)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6b38761759fc658)]
    fn native_f6b38761759fc658(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6b38761759fc658"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6b38761759fc658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6B38761759FC658,
        GROUP_NAME,
        "count_rust_instagram_d_d_d_f6b38761759fc658"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6b38761759fc658)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6b38761759fc658)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6b38761759fc658)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6b38761759fc658)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6b38761759fc658)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6b38761759fc658)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6b38761759fc658)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6b38761759fc658)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6b38761759fc658)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6b38761759fc658)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6b38761759fc658)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6b38761759fc658)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6b38761759fc658)]
    fn rust_f6b38761759fc658(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6b38761759fc658"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6b38761759fc658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6B38761759FC658,
        GROUP_NAME,
        "count_rust_instagram_d_d_d_f6b38761759fc658"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6b38761759fc658)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6b38761759fc658)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6b38761759fc658)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6b38761759fc658)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6b38761759fc658)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6b38761759fc658)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6b38761759fc658)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6b38761759fc658)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6b38761759fc658)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6b38761759fc658)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6b38761759fc658)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6b38761759fc658)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6b38761759fc658)]
    fn reference_f6b38761759fc658(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6b38761759fc658"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f74c23f4488e1071(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F74C23F4488E1071,
        GROUP_NAME,
        "count_pcre_obs_d_d_d_f74c23f4488e1071"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f74c23f4488e1071)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f74c23f4488e1071)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f74c23f4488e1071)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f74c23f4488e1071)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f74c23f4488e1071)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f74c23f4488e1071)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f74c23f4488e1071)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f74c23f4488e1071)]
    #[bench::space_run(args = (8usize), setup = setup_native_f74c23f4488e1071)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f74c23f4488e1071)]
    #[bench::alternating(args = (10usize), setup = setup_native_f74c23f4488e1071)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f74c23f4488e1071)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f74c23f4488e1071)]
    fn native_f74c23f4488e1071(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f74c23f4488e1071"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f74c23f4488e1071(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F74C23F4488E1071,
        GROUP_NAME,
        "count_rust_obs_d_d_d_f74c23f4488e1071"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f74c23f4488e1071)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f74c23f4488e1071)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f74c23f4488e1071)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f74c23f4488e1071)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f74c23f4488e1071)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f74c23f4488e1071)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f74c23f4488e1071)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f74c23f4488e1071)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f74c23f4488e1071)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f74c23f4488e1071)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f74c23f4488e1071)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f74c23f4488e1071)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f74c23f4488e1071)]
    fn rust_f74c23f4488e1071(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f74c23f4488e1071"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f74c23f4488e1071(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F74C23F4488E1071,
        GROUP_NAME,
        "count_rust_obs_d_d_d_f74c23f4488e1071"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f74c23f4488e1071)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f74c23f4488e1071)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f74c23f4488e1071)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f74c23f4488e1071)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f74c23f4488e1071)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f74c23f4488e1071)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f74c23f4488e1071)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f74c23f4488e1071)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f74c23f4488e1071)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f74c23f4488e1071)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f74c23f4488e1071)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f74c23f4488e1071)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f74c23f4488e1071)]
    fn reference_f74c23f4488e1071(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f74c23f4488e1071"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8b8b08cd0f4c441(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8B8B08CD0F4C441,
        GROUP_NAME,
        "count_pcre_aol_d_d_aolbuild_f8b8b08cd0f4c441"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8b8b08cd0f4c441)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8b8b08cd0f4c441)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8b8b08cd0f4c441)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8b8b08cd0f4c441)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8b8b08cd0f4c441)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8b8b08cd0f4c441)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8b8b08cd0f4c441)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8b8b08cd0f4c441)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8b8b08cd0f4c441)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8b8b08cd0f4c441)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8b8b08cd0f4c441)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8b8b08cd0f4c441)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8b8b08cd0f4c441)]
    fn native_f8b8b08cd0f4c441(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8b8b08cd0f4c441"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8b8b08cd0f4c441(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8B8B08CD0F4C441,
        GROUP_NAME,
        "count_rust_aol_d_d_aolbuild_f8b8b08cd0f4c441"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8b8b08cd0f4c441)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8b8b08cd0f4c441)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8b8b08cd0f4c441)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8b8b08cd0f4c441)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8b8b08cd0f4c441)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8b8b08cd0f4c441)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8b8b08cd0f4c441)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8b8b08cd0f4c441)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8b8b08cd0f4c441)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8b8b08cd0f4c441)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8b8b08cd0f4c441)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8b8b08cd0f4c441)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8b8b08cd0f4c441)]
    fn rust_f8b8b08cd0f4c441(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8b8b08cd0f4c441"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8b8b08cd0f4c441(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8B8B08CD0F4C441,
        GROUP_NAME,
        "count_rust_aol_d_d_aolbuild_f8b8b08cd0f4c441"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8b8b08cd0f4c441)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8b8b08cd0f4c441)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8b8b08cd0f4c441)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8b8b08cd0f4c441)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8b8b08cd0f4c441)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8b8b08cd0f4c441)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8b8b08cd0f4c441)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8b8b08cd0f4c441)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8b8b08cd0f4c441)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8b8b08cd0f4c441)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8b8b08cd0f4c441)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8b8b08cd0f4c441)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8b8b08cd0f4c441)]
    fn reference_f8b8b08cd0f4c441(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8b8b08cd0f4c441"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc93fe15cf349f6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC93FE15CF349F6E,
        GROUP_NAME,
        "count_pcre_trailer_d_d_d_fc93fe15cf349f6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc93fe15cf349f6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc93fe15cf349f6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc93fe15cf349f6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc93fe15cf349f6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc93fe15cf349f6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc93fe15cf349f6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc93fe15cf349f6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc93fe15cf349f6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc93fe15cf349f6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc93fe15cf349f6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc93fe15cf349f6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc93fe15cf349f6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc93fe15cf349f6e)]
    fn native_fc93fe15cf349f6e(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc93fe15cf349f6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc93fe15cf349f6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC93FE15CF349F6E,
        GROUP_NAME,
        "count_rust_trailer_d_d_d_fc93fe15cf349f6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc93fe15cf349f6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc93fe15cf349f6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc93fe15cf349f6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc93fe15cf349f6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc93fe15cf349f6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc93fe15cf349f6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc93fe15cf349f6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc93fe15cf349f6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc93fe15cf349f6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc93fe15cf349f6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc93fe15cf349f6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc93fe15cf349f6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc93fe15cf349f6e)]
    fn rust_fc93fe15cf349f6e(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc93fe15cf349f6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc93fe15cf349f6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC93FE15CF349F6E,
        GROUP_NAME,
        "count_rust_trailer_d_d_d_fc93fe15cf349f6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc93fe15cf349f6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc93fe15cf349f6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc93fe15cf349f6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc93fe15cf349f6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc93fe15cf349f6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc93fe15cf349f6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc93fe15cf349f6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc93fe15cf349f6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc93fe15cf349f6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc93fe15cf349f6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc93fe15cf349f6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc93fe15cf349f6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc93fe15cf349f6e)]
    fn reference_fc93fe15cf349f6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc93fe15cf349f6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5838e27d09b1743(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5838E27D09B1743,
        GROUP_NAME,
        "count_pcre_chrome_d_d_d_f5838e27d09b1743"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5838e27d09b1743)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5838e27d09b1743)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5838e27d09b1743)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5838e27d09b1743)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5838e27d09b1743)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5838e27d09b1743)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5838e27d09b1743)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5838e27d09b1743)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5838e27d09b1743)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5838e27d09b1743)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5838e27d09b1743)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5838e27d09b1743)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5838e27d09b1743)]
    fn native_f5838e27d09b1743(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5838e27d09b1743"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5838e27d09b1743(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5838E27D09B1743,
        GROUP_NAME,
        "count_rust_chrome_d_d_d_f5838e27d09b1743"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5838e27d09b1743)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5838e27d09b1743)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5838e27d09b1743)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5838e27d09b1743)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5838e27d09b1743)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5838e27d09b1743)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5838e27d09b1743)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5838e27d09b1743)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5838e27d09b1743)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5838e27d09b1743)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5838e27d09b1743)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5838e27d09b1743)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5838e27d09b1743)]
    fn rust_f5838e27d09b1743(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5838e27d09b1743"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5838e27d09b1743(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5838E27D09B1743,
        GROUP_NAME,
        "count_rust_chrome_d_d_d_f5838e27d09b1743"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5838e27d09b1743)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5838e27d09b1743)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5838e27d09b1743)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5838e27d09b1743)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5838e27d09b1743)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5838e27d09b1743)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5838e27d09b1743)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5838e27d09b1743)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5838e27d09b1743)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5838e27d09b1743)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5838e27d09b1743)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5838e27d09b1743)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5838e27d09b1743)]
    fn reference_f5838e27d09b1743(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5838e27d09b1743"
        );
        std::hint::black_box(result)
    }
    fn setup_native_50eb85e70c7c542f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_50EB85E70C7C542F,
        GROUP_NAME,
        "count_pcre_chrome_d_d_d_50eb85e70c7c542f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_50eb85e70c7c542f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_50eb85e70c7c542f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_50eb85e70c7c542f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_50eb85e70c7c542f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_50eb85e70c7c542f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_50eb85e70c7c542f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_50eb85e70c7c542f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_50eb85e70c7c542f)]
    #[bench::space_run(args = (8usize), setup = setup_native_50eb85e70c7c542f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_50eb85e70c7c542f)]
    #[bench::alternating(args = (10usize), setup = setup_native_50eb85e70c7c542f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_50eb85e70c7c542f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_50eb85e70c7c542f)]
    fn native_50eb85e70c7c542f(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_50eb85e70c7c542f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50eb85e70c7c542f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50EB85E70C7C542F,
        GROUP_NAME,
        "count_rust_chrome_d_d_d_50eb85e70c7c542f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50eb85e70c7c542f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50eb85e70c7c542f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50eb85e70c7c542f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50eb85e70c7c542f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50eb85e70c7c542f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50eb85e70c7c542f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50eb85e70c7c542f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50eb85e70c7c542f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50eb85e70c7c542f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50eb85e70c7c542f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50eb85e70c7c542f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50eb85e70c7c542f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50eb85e70c7c542f)]
    fn rust_50eb85e70c7c542f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50eb85e70c7c542f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50eb85e70c7c542f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50EB85E70C7C542F,
        GROUP_NAME,
        "count_rust_chrome_d_d_d_50eb85e70c7c542f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50eb85e70c7c542f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50eb85e70c7c542f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50eb85e70c7c542f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50eb85e70c7c542f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50eb85e70c7c542f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50eb85e70c7c542f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50eb85e70c7c542f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50eb85e70c7c542f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50eb85e70c7c542f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50eb85e70c7c542f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50eb85e70c7c542f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50eb85e70c7c542f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50eb85e70c7c542f)]
    fn reference_50eb85e70c7c542f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50eb85e70c7c542f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b2e1c1a63f7f078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B2E1C1A63F7F078,
        GROUP_NAME,
        "count_pcre_ccleaner_d_d_d_1b2e1c1a63f7f078"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b2e1c1a63f7f078)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b2e1c1a63f7f078)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b2e1c1a63f7f078)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b2e1c1a63f7f078)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b2e1c1a63f7f078)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b2e1c1a63f7f078)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b2e1c1a63f7f078)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b2e1c1a63f7f078)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b2e1c1a63f7f078)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b2e1c1a63f7f078)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b2e1c1a63f7f078)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b2e1c1a63f7f078)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b2e1c1a63f7f078)]
    fn native_1b2e1c1a63f7f078(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b2e1c1a63f7f078"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b2e1c1a63f7f078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B2E1C1A63F7F078,
        GROUP_NAME,
        "count_rust_ccleaner_d_d_d_1b2e1c1a63f7f078"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b2e1c1a63f7f078)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b2e1c1a63f7f078)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b2e1c1a63f7f078)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b2e1c1a63f7f078)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b2e1c1a63f7f078)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b2e1c1a63f7f078)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b2e1c1a63f7f078)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b2e1c1a63f7f078)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b2e1c1a63f7f078)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b2e1c1a63f7f078)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b2e1c1a63f7f078)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b2e1c1a63f7f078)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b2e1c1a63f7f078)]
    fn rust_1b2e1c1a63f7f078(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b2e1c1a63f7f078"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b2e1c1a63f7f078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B2E1C1A63F7F078,
        GROUP_NAME,
        "count_rust_ccleaner_d_d_d_1b2e1c1a63f7f078"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b2e1c1a63f7f078)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b2e1c1a63f7f078)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b2e1c1a63f7f078)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b2e1c1a63f7f078)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b2e1c1a63f7f078)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b2e1c1a63f7f078)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b2e1c1a63f7f078)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b2e1c1a63f7f078)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b2e1c1a63f7f078)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b2e1c1a63f7f078)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b2e1c1a63f7f078)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b2e1c1a63f7f078)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b2e1c1a63f7f078)]
    fn reference_1b2e1c1a63f7f078(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b2e1c1a63f7f078"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29eaf23f36f87633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29EAF23F36F87633,
        GROUP_NAME,
        "count_pcre_snapchat_d_d_d_29eaf23f36f87633"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29eaf23f36f87633)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29eaf23f36f87633)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29eaf23f36f87633)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29eaf23f36f87633)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29eaf23f36f87633)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29eaf23f36f87633)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29eaf23f36f87633)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29eaf23f36f87633)]
    #[bench::space_run(args = (8usize), setup = setup_native_29eaf23f36f87633)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29eaf23f36f87633)]
    #[bench::alternating(args = (10usize), setup = setup_native_29eaf23f36f87633)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29eaf23f36f87633)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29eaf23f36f87633)]
    fn native_29eaf23f36f87633(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29eaf23f36f87633"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29eaf23f36f87633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29EAF23F36F87633,
        GROUP_NAME,
        "count_rust_snapchat_d_d_d_29eaf23f36f87633"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29eaf23f36f87633)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29eaf23f36f87633)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29eaf23f36f87633)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29eaf23f36f87633)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29eaf23f36f87633)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29eaf23f36f87633)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29eaf23f36f87633)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29eaf23f36f87633)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29eaf23f36f87633)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29eaf23f36f87633)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29eaf23f36f87633)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29eaf23f36f87633)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29eaf23f36f87633)]
    fn rust_29eaf23f36f87633(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29eaf23f36f87633"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29eaf23f36f87633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29EAF23F36F87633,
        GROUP_NAME,
        "count_rust_snapchat_d_d_d_29eaf23f36f87633"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29eaf23f36f87633)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29eaf23f36f87633)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29eaf23f36f87633)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29eaf23f36f87633)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29eaf23f36f87633)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29eaf23f36f87633)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29eaf23f36f87633)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29eaf23f36f87633)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29eaf23f36f87633)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29eaf23f36f87633)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29eaf23f36f87633)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29eaf23f36f87633)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29eaf23f36f87633)]
    fn reference_29eaf23f36f87633(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29eaf23f36f87633"
        );
        std::hint::black_box(result)
    }
    fn setup_native_363ab6409b0572ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_363AB6409B0572EF,
        GROUP_NAME,
        "count_pcre_bdhonorbrowser_d_d_d_363ab6409b0572ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_363ab6409b0572ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_363ab6409b0572ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_363ab6409b0572ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_363ab6409b0572ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_363ab6409b0572ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_363ab6409b0572ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_363ab6409b0572ef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_363ab6409b0572ef)]
    #[bench::space_run(args = (8usize), setup = setup_native_363ab6409b0572ef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_363ab6409b0572ef)]
    #[bench::alternating(args = (10usize), setup = setup_native_363ab6409b0572ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_363ab6409b0572ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_363ab6409b0572ef)]
    fn native_363ab6409b0572ef(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_363ab6409b0572ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_363ab6409b0572ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_363AB6409B0572EF,
        GROUP_NAME,
        "count_rust_bdhonorbrowser_d_d_d_363ab6409b0572ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_363ab6409b0572ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_363ab6409b0572ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_363ab6409b0572ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_363ab6409b0572ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_363ab6409b0572ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_363ab6409b0572ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_363ab6409b0572ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_363ab6409b0572ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_363ab6409b0572ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_363ab6409b0572ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_363ab6409b0572ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_363ab6409b0572ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_363ab6409b0572ef)]
    fn rust_363ab6409b0572ef(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_363ab6409b0572ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_363ab6409b0572ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_363AB6409B0572EF,
        GROUP_NAME,
        "count_rust_bdhonorbrowser_d_d_d_363ab6409b0572ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_363ab6409b0572ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_363ab6409b0572ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_363ab6409b0572ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_363ab6409b0572ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_363ab6409b0572ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_363ab6409b0572ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_363ab6409b0572ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_363ab6409b0572ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_363ab6409b0572ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_363ab6409b0572ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_363ab6409b0572ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_363ab6409b0572ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_363ab6409b0572ef)]
    fn reference_363ab6409b0572ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_363ab6409b0572ef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37ad5e89cd1e2531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37AD5E89CD1E2531,
        GROUP_NAME,
        "count_pcre_odin_d_d_d_37ad5e89cd1e2531"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37ad5e89cd1e2531)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37ad5e89cd1e2531)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37ad5e89cd1e2531)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37ad5e89cd1e2531)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37ad5e89cd1e2531)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37ad5e89cd1e2531)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37ad5e89cd1e2531)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37ad5e89cd1e2531)]
    #[bench::space_run(args = (8usize), setup = setup_native_37ad5e89cd1e2531)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37ad5e89cd1e2531)]
    #[bench::alternating(args = (10usize), setup = setup_native_37ad5e89cd1e2531)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37ad5e89cd1e2531)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37ad5e89cd1e2531)]
    fn native_37ad5e89cd1e2531(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37ad5e89cd1e2531"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37ad5e89cd1e2531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37AD5E89CD1E2531,
        GROUP_NAME,
        "count_rust_odin_d_d_d_37ad5e89cd1e2531"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37ad5e89cd1e2531)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37ad5e89cd1e2531)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37ad5e89cd1e2531)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37ad5e89cd1e2531)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37ad5e89cd1e2531)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37ad5e89cd1e2531)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37ad5e89cd1e2531)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37ad5e89cd1e2531)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37ad5e89cd1e2531)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37ad5e89cd1e2531)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37ad5e89cd1e2531)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37ad5e89cd1e2531)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37ad5e89cd1e2531)]
    fn rust_37ad5e89cd1e2531(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37ad5e89cd1e2531"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37ad5e89cd1e2531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37AD5E89CD1E2531,
        GROUP_NAME,
        "count_rust_odin_d_d_d_37ad5e89cd1e2531"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37ad5e89cd1e2531)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37ad5e89cd1e2531)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37ad5e89cd1e2531)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37ad5e89cd1e2531)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37ad5e89cd1e2531)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37ad5e89cd1e2531)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37ad5e89cd1e2531)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37ad5e89cd1e2531)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37ad5e89cd1e2531)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37ad5e89cd1e2531)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37ad5e89cd1e2531)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37ad5e89cd1e2531)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37ad5e89cd1e2531)]
    fn reference_37ad5e89cd1e2531(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37ad5e89cd1e2531"
        );
        std::hint::black_box(result)
    }
    fn setup_native_513a2fe7db5cab66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_513A2FE7DB5CAB66,
        GROUP_NAME,
        "count_pcre_115browser_d_d_d_513a2fe7db5cab66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_513a2fe7db5cab66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_513a2fe7db5cab66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_513a2fe7db5cab66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_513a2fe7db5cab66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_513a2fe7db5cab66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_513a2fe7db5cab66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_513a2fe7db5cab66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_513a2fe7db5cab66)]
    #[bench::space_run(args = (8usize), setup = setup_native_513a2fe7db5cab66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_513a2fe7db5cab66)]
    #[bench::alternating(args = (10usize), setup = setup_native_513a2fe7db5cab66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_513a2fe7db5cab66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_513a2fe7db5cab66)]
    fn native_513a2fe7db5cab66(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_513a2fe7db5cab66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_513a2fe7db5cab66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_513A2FE7DB5CAB66,
        GROUP_NAME,
        "count_rust_115browser_d_d_d_513a2fe7db5cab66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_513a2fe7db5cab66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_513a2fe7db5cab66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_513a2fe7db5cab66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_513a2fe7db5cab66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_513a2fe7db5cab66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_513a2fe7db5cab66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_513a2fe7db5cab66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_513a2fe7db5cab66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_513a2fe7db5cab66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_513a2fe7db5cab66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_513a2fe7db5cab66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_513a2fe7db5cab66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_513a2fe7db5cab66)]
    fn rust_513a2fe7db5cab66(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_513a2fe7db5cab66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_513a2fe7db5cab66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_513A2FE7DB5CAB66,
        GROUP_NAME,
        "count_rust_115browser_d_d_d_513a2fe7db5cab66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_513a2fe7db5cab66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_513a2fe7db5cab66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_513a2fe7db5cab66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_513a2fe7db5cab66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_513a2fe7db5cab66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_513a2fe7db5cab66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_513a2fe7db5cab66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_513a2fe7db5cab66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_513a2fe7db5cab66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_513a2fe7db5cab66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_513a2fe7db5cab66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_513a2fe7db5cab66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_513a2fe7db5cab66)]
    fn reference_513a2fe7db5cab66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_513a2fe7db5cab66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a49b764fb259610(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A49B764FB259610,
        GROUP_NAME,
        "count_pcre_crmo_d_d_d_6a49b764fb259610"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a49b764fb259610)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a49b764fb259610)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a49b764fb259610)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a49b764fb259610)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a49b764fb259610)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a49b764fb259610)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a49b764fb259610)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a49b764fb259610)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a49b764fb259610)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a49b764fb259610)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a49b764fb259610)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a49b764fb259610)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a49b764fb259610)]
    fn native_6a49b764fb259610(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a49b764fb259610"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a49b764fb259610(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A49B764FB259610,
        GROUP_NAME,
        "count_rust_crmo_d_d_d_6a49b764fb259610"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a49b764fb259610)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a49b764fb259610)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a49b764fb259610)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a49b764fb259610)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a49b764fb259610)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a49b764fb259610)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a49b764fb259610)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a49b764fb259610)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a49b764fb259610)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a49b764fb259610)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a49b764fb259610)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a49b764fb259610)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a49b764fb259610)]
    fn rust_6a49b764fb259610(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a49b764fb259610"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a49b764fb259610(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A49B764FB259610,
        GROUP_NAME,
        "count_rust_crmo_d_d_d_6a49b764fb259610"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a49b764fb259610)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a49b764fb259610)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a49b764fb259610)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a49b764fb259610)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a49b764fb259610)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a49b764fb259610)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a49b764fb259610)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a49b764fb259610)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a49b764fb259610)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a49b764fb259610)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a49b764fb259610)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a49b764fb259610)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a49b764fb259610)]
    fn reference_6a49b764fb259610(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a49b764fb259610"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d25077fa41ee6c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D25077FA41EE6C9,
        GROUP_NAME,
        "count_pcre_norton_d_d_d_6d25077fa41ee6c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d25077fa41ee6c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d25077fa41ee6c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d25077fa41ee6c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d25077fa41ee6c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d25077fa41ee6c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d25077fa41ee6c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d25077fa41ee6c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d25077fa41ee6c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d25077fa41ee6c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d25077fa41ee6c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d25077fa41ee6c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d25077fa41ee6c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d25077fa41ee6c9)]
    fn native_6d25077fa41ee6c9(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d25077fa41ee6c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d25077fa41ee6c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D25077FA41EE6C9,
        GROUP_NAME,
        "count_rust_norton_d_d_d_6d25077fa41ee6c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d25077fa41ee6c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d25077fa41ee6c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d25077fa41ee6c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d25077fa41ee6c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d25077fa41ee6c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d25077fa41ee6c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d25077fa41ee6c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d25077fa41ee6c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d25077fa41ee6c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d25077fa41ee6c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d25077fa41ee6c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d25077fa41ee6c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d25077fa41ee6c9)]
    fn rust_6d25077fa41ee6c9(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d25077fa41ee6c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d25077fa41ee6c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D25077FA41EE6C9,
        GROUP_NAME,
        "count_rust_norton_d_d_d_6d25077fa41ee6c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d25077fa41ee6c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d25077fa41ee6c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d25077fa41ee6c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d25077fa41ee6c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d25077fa41ee6c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d25077fa41ee6c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d25077fa41ee6c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d25077fa41ee6c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d25077fa41ee6c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d25077fa41ee6c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d25077fa41ee6c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d25077fa41ee6c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d25077fa41ee6c9)]
    fn reference_6d25077fa41ee6c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d25077fa41ee6c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79955e52a42513c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79955E52A42513C0,
        GROUP_NAME,
        "count_pcre_atom_d_d_d_79955e52a42513c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79955e52a42513c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79955e52a42513c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79955e52a42513c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79955e52a42513c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79955e52a42513c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79955e52a42513c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79955e52a42513c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79955e52a42513c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_79955e52a42513c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79955e52a42513c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_79955e52a42513c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79955e52a42513c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79955e52a42513c0)]
    fn native_79955e52a42513c0(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79955e52a42513c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79955e52a42513c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79955E52A42513C0,
        GROUP_NAME,
        "count_rust_atom_d_d_d_79955e52a42513c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79955e52a42513c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79955e52a42513c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79955e52a42513c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79955e52a42513c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79955e52a42513c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79955e52a42513c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79955e52a42513c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79955e52a42513c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79955e52a42513c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79955e52a42513c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79955e52a42513c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79955e52a42513c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79955e52a42513c0)]
    fn rust_79955e52a42513c0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79955e52a42513c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79955e52a42513c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79955E52A42513C0,
        GROUP_NAME,
        "count_rust_atom_d_d_d_79955e52a42513c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79955e52a42513c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79955e52a42513c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79955e52a42513c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79955e52a42513c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79955e52a42513c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79955e52a42513c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79955e52a42513c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79955e52a42513c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79955e52a42513c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79955e52a42513c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79955e52a42513c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79955e52a42513c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79955e52a42513c0)]
    fn reference_79955e52a42513c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79955e52a42513c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f060a6fe887e2e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F060A6FE887E2E2,
        GROUP_NAME,
        "count_pcre_crosswalk_d_d_d_7f060a6fe887e2e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f060a6fe887e2e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f060a6fe887e2e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f060a6fe887e2e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f060a6fe887e2e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f060a6fe887e2e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f060a6fe887e2e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f060a6fe887e2e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f060a6fe887e2e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f060a6fe887e2e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f060a6fe887e2e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f060a6fe887e2e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f060a6fe887e2e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f060a6fe887e2e2)]
    fn native_7f060a6fe887e2e2(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f060a6fe887e2e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f060a6fe887e2e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F060A6FE887E2E2,
        GROUP_NAME,
        "count_rust_crosswalk_d_d_d_7f060a6fe887e2e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f060a6fe887e2e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f060a6fe887e2e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f060a6fe887e2e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f060a6fe887e2e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f060a6fe887e2e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f060a6fe887e2e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f060a6fe887e2e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f060a6fe887e2e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f060a6fe887e2e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f060a6fe887e2e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f060a6fe887e2e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f060a6fe887e2e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f060a6fe887e2e2)]
    fn rust_7f060a6fe887e2e2(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f060a6fe887e2e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f060a6fe887e2e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F060A6FE887E2E2,
        GROUP_NAME,
        "count_rust_crosswalk_d_d_d_7f060a6fe887e2e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f060a6fe887e2e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f060a6fe887e2e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f060a6fe887e2e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f060a6fe887e2e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f060a6fe887e2e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f060a6fe887e2e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f060a6fe887e2e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f060a6fe887e2e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f060a6fe887e2e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f060a6fe887e2e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f060a6fe887e2e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f060a6fe887e2e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f060a6fe887e2e2)]
    fn reference_7f060a6fe887e2e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f060a6fe887e2e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b22a1495081000c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B22A1495081000C,
        GROUP_NAME,
        "count_pcre_avira_d_d_d_8b22a1495081000c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b22a1495081000c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b22a1495081000c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b22a1495081000c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b22a1495081000c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b22a1495081000c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b22a1495081000c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b22a1495081000c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b22a1495081000c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b22a1495081000c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b22a1495081000c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b22a1495081000c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b22a1495081000c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b22a1495081000c)]
    fn native_8b22a1495081000c(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b22a1495081000c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b22a1495081000c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B22A1495081000C,
        GROUP_NAME,
        "count_rust_avira_d_d_d_8b22a1495081000c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b22a1495081000c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b22a1495081000c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b22a1495081000c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b22a1495081000c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b22a1495081000c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b22a1495081000c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b22a1495081000c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b22a1495081000c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b22a1495081000c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b22a1495081000c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b22a1495081000c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b22a1495081000c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b22a1495081000c)]
    fn rust_8b22a1495081000c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b22a1495081000c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b22a1495081000c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B22A1495081000C,
        GROUP_NAME,
        "count_rust_avira_d_d_d_8b22a1495081000c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b22a1495081000c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b22a1495081000c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b22a1495081000c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b22a1495081000c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b22a1495081000c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b22a1495081000c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b22a1495081000c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b22a1495081000c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b22a1495081000c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b22a1495081000c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b22a1495081000c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b22a1495081000c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b22a1495081000c)]
    fn reference_8b22a1495081000c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b22a1495081000c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a0bf1f841c9fc10a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A0BF1F841C9FC10A,
        GROUP_NAME,
        "count_pcre_s40ovibrowser_d_d_d_a0bf1f841c9fc10a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a0bf1f841c9fc10a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a0bf1f841c9fc10a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a0bf1f841c9fc10a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a0bf1f841c9fc10a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a0bf1f841c9fc10a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a0bf1f841c9fc10a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a0bf1f841c9fc10a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a0bf1f841c9fc10a)]
    #[bench::space_run(args = (8usize), setup = setup_native_a0bf1f841c9fc10a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a0bf1f841c9fc10a)]
    #[bench::alternating(args = (10usize), setup = setup_native_a0bf1f841c9fc10a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a0bf1f841c9fc10a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a0bf1f841c9fc10a)]
    fn native_a0bf1f841c9fc10a(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a0bf1f841c9fc10a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0bf1f841c9fc10a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0BF1F841C9FC10A,
        GROUP_NAME,
        "count_rust_s40ovibrowser_d_d_d_a0bf1f841c9fc10a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0bf1f841c9fc10a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0bf1f841c9fc10a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0bf1f841c9fc10a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0bf1f841c9fc10a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0bf1f841c9fc10a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0bf1f841c9fc10a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0bf1f841c9fc10a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0bf1f841c9fc10a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0bf1f841c9fc10a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0bf1f841c9fc10a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0bf1f841c9fc10a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0bf1f841c9fc10a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0bf1f841c9fc10a)]
    fn rust_a0bf1f841c9fc10a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0bf1f841c9fc10a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0bf1f841c9fc10a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0BF1F841C9FC10A,
        GROUP_NAME,
        "count_rust_s40ovibrowser_d_d_d_a0bf1f841c9fc10a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0bf1f841c9fc10a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0bf1f841c9fc10a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0bf1f841c9fc10a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0bf1f841c9fc10a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0bf1f841c9fc10a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0bf1f841c9fc10a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0bf1f841c9fc10a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0bf1f841c9fc10a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0bf1f841c9fc10a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0bf1f841c9fc10a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0bf1f841c9fc10a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0bf1f841c9fc10a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0bf1f841c9fc10a)]
    fn reference_a0bf1f841c9fc10a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0bf1f841c9fc10a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b90c4206c667d6e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B90C4206C667D6E8,
        GROUP_NAME,
        "count_pcre_wmplayer_d_d_d_b90c4206c667d6e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b90c4206c667d6e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b90c4206c667d6e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b90c4206c667d6e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b90c4206c667d6e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b90c4206c667d6e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b90c4206c667d6e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b90c4206c667d6e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b90c4206c667d6e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_b90c4206c667d6e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b90c4206c667d6e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_b90c4206c667d6e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b90c4206c667d6e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b90c4206c667d6e8)]
    fn native_b90c4206c667d6e8(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b90c4206c667d6e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b90c4206c667d6e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B90C4206C667D6E8,
        GROUP_NAME,
        "count_rust_wmplayer_d_d_d_b90c4206c667d6e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b90c4206c667d6e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b90c4206c667d6e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b90c4206c667d6e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b90c4206c667d6e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b90c4206c667d6e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b90c4206c667d6e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b90c4206c667d6e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b90c4206c667d6e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b90c4206c667d6e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b90c4206c667d6e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b90c4206c667d6e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b90c4206c667d6e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b90c4206c667d6e8)]
    fn rust_b90c4206c667d6e8(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b90c4206c667d6e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b90c4206c667d6e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B90C4206C667D6E8,
        GROUP_NAME,
        "count_rust_wmplayer_d_d_d_b90c4206c667d6e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b90c4206c667d6e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b90c4206c667d6e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b90c4206c667d6e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b90c4206c667d6e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b90c4206c667d6e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b90c4206c667d6e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b90c4206c667d6e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b90c4206c667d6e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b90c4206c667d6e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b90c4206c667d6e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b90c4206c667d6e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b90c4206c667d6e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b90c4206c667d6e8)]
    fn reference_b90c4206c667d6e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b90c4206c667d6e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8d5a63849e9de36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8D5A63849E9DE36,
        GROUP_NAME,
        "count_pcre_heytapbrowser_d_d_d_d8d5a63849e9de36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8d5a63849e9de36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8d5a63849e9de36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8d5a63849e9de36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8d5a63849e9de36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8d5a63849e9de36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8d5a63849e9de36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8d5a63849e9de36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8d5a63849e9de36)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8d5a63849e9de36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8d5a63849e9de36)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8d5a63849e9de36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8d5a63849e9de36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8d5a63849e9de36)]
    fn native_d8d5a63849e9de36(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8d5a63849e9de36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8d5a63849e9de36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8D5A63849E9DE36,
        GROUP_NAME,
        "count_rust_heytapbrowser_d_d_d_d8d5a63849e9de36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8d5a63849e9de36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8d5a63849e9de36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8d5a63849e9de36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8d5a63849e9de36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8d5a63849e9de36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8d5a63849e9de36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8d5a63849e9de36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8d5a63849e9de36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8d5a63849e9de36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8d5a63849e9de36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8d5a63849e9de36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8d5a63849e9de36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8d5a63849e9de36)]
    fn rust_d8d5a63849e9de36(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8d5a63849e9de36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8d5a63849e9de36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8D5A63849E9DE36,
        GROUP_NAME,
        "count_rust_heytapbrowser_d_d_d_d8d5a63849e9de36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8d5a63849e9de36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8d5a63849e9de36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8d5a63849e9de36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8d5a63849e9de36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8d5a63849e9de36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8d5a63849e9de36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8d5a63849e9de36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8d5a63849e9de36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8d5a63849e9de36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8d5a63849e9de36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8d5a63849e9de36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8d5a63849e9de36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8d5a63849e9de36)]
    fn reference_d8d5a63849e9de36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8d5a63849e9de36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc2c681c376d02ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC2C681C376D02AE,
        GROUP_NAME,
        "count_pcre_aolshield_d_d_d_dc2c681c376d02ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc2c681c376d02ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc2c681c376d02ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc2c681c376d02ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc2c681c376d02ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc2c681c376d02ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc2c681c376d02ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc2c681c376d02ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc2c681c376d02ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc2c681c376d02ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc2c681c376d02ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc2c681c376d02ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc2c681c376d02ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc2c681c376d02ae)]
    fn native_dc2c681c376d02ae(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc2c681c376d02ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc2c681c376d02ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC2C681C376D02AE,
        GROUP_NAME,
        "count_rust_aolshield_d_d_d_dc2c681c376d02ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc2c681c376d02ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc2c681c376d02ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc2c681c376d02ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc2c681c376d02ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc2c681c376d02ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc2c681c376d02ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc2c681c376d02ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc2c681c376d02ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc2c681c376d02ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc2c681c376d02ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc2c681c376d02ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc2c681c376d02ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc2c681c376d02ae)]
    fn rust_dc2c681c376d02ae(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc2c681c376d02ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc2c681c376d02ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC2C681C376D02AE,
        GROUP_NAME,
        "count_rust_aolshield_d_d_d_dc2c681c376d02ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc2c681c376d02ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc2c681c376d02ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc2c681c376d02ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc2c681c376d02ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc2c681c376d02ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc2c681c376d02ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc2c681c376d02ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc2c681c376d02ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc2c681c376d02ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc2c681c376d02ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc2c681c376d02ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc2c681c376d02ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc2c681c376d02ae)]
    fn reference_dc2c681c376d02ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc2c681c376d02ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de72849331bbb935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE72849331BBB935,
        GROUP_NAME,
        "count_pcre_sberbrowser_d_d_d_de72849331bbb935"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de72849331bbb935)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de72849331bbb935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de72849331bbb935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de72849331bbb935)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de72849331bbb935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de72849331bbb935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de72849331bbb935)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de72849331bbb935)]
    #[bench::space_run(args = (8usize), setup = setup_native_de72849331bbb935)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de72849331bbb935)]
    #[bench::alternating(args = (10usize), setup = setup_native_de72849331bbb935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de72849331bbb935)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de72849331bbb935)]
    fn native_de72849331bbb935(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de72849331bbb935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de72849331bbb935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE72849331BBB935,
        GROUP_NAME,
        "count_rust_sberbrowser_d_d_d_de72849331bbb935"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de72849331bbb935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de72849331bbb935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de72849331bbb935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de72849331bbb935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de72849331bbb935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de72849331bbb935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de72849331bbb935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de72849331bbb935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de72849331bbb935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de72849331bbb935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de72849331bbb935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de72849331bbb935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de72849331bbb935)]
    fn rust_de72849331bbb935(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de72849331bbb935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de72849331bbb935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE72849331BBB935,
        GROUP_NAME,
        "count_rust_sberbrowser_d_d_d_de72849331bbb935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de72849331bbb935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de72849331bbb935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de72849331bbb935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de72849331bbb935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de72849331bbb935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de72849331bbb935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de72849331bbb935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de72849331bbb935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de72849331bbb935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de72849331bbb935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de72849331bbb935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de72849331bbb935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de72849331bbb935)]
    fn reference_de72849331bbb935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de72849331bbb935"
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
                criterion::BenchmarkId::new(NATIVE_E1DCD8BEB4A8FDCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1dcd8beb4a8fdcd(regime);
                    bencher.iter(|| native_e1dcd8beb4a8fdcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1DCD8BEB4A8FDCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1dcd8beb4a8fdcd(regime);
                    bencher.iter(|| rust_e1dcd8beb4a8fdcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1DCD8BEB4A8FDCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1dcd8beb4a8fdcd(regime);
                    bencher.iter(|| reference_e1dcd8beb4a8fdcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E45ED82173062250.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e45ed82173062250(regime);
                    bencher.iter(|| native_e45ed82173062250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E45ED82173062250.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e45ed82173062250(regime);
                    bencher.iter(|| rust_e45ed82173062250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E45ED82173062250.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e45ed82173062250(regime);
                    bencher.iter(|| reference_e45ed82173062250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7BBE2CE3009D293.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7bbe2ce3009d293(regime);
                    bencher.iter(|| native_e7bbe2ce3009d293(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7BBE2CE3009D293.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7bbe2ce3009d293(regime);
                    bencher.iter(|| rust_e7bbe2ce3009d293(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7BBE2CE3009D293.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7bbe2ce3009d293(regime);
                    bencher.iter(|| reference_e7bbe2ce3009d293(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9DACAF6C97AC218.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9dacaf6c97ac218(regime);
                    bencher.iter(|| native_e9dacaf6c97ac218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9DACAF6C97AC218.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9dacaf6c97ac218(regime);
                    bencher.iter(|| rust_e9dacaf6c97ac218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9DACAF6C97AC218.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9dacaf6c97ac218(regime);
                    bencher.iter(|| reference_e9dacaf6c97ac218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE621E7B75422AEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee621e7b75422aeb(regime);
                    bencher.iter(|| native_ee621e7b75422aeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE621E7B75422AEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee621e7b75422aeb(regime);
                    bencher.iter(|| rust_ee621e7b75422aeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE621E7B75422AEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee621e7b75422aeb(regime);
                    bencher.iter(|| reference_ee621e7b75422aeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF6A77EFA58B987F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef6a77efa58b987f(regime);
                    bencher.iter(|| native_ef6a77efa58b987f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF6A77EFA58B987F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef6a77efa58b987f(regime);
                    bencher.iter(|| rust_ef6a77efa58b987f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF6A77EFA58B987F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef6a77efa58b987f(regime);
                    bencher.iter(|| reference_ef6a77efa58b987f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0FFB51A42EC9582.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0ffb51a42ec9582(regime);
                    bencher.iter(|| native_f0ffb51a42ec9582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0FFB51A42EC9582.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0ffb51a42ec9582(regime);
                    bencher.iter(|| rust_f0ffb51a42ec9582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0FFB51A42EC9582.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0ffb51a42ec9582(regime);
                    bencher.iter(|| reference_f0ffb51a42ec9582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1EC54EA354E5625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1ec54ea354e5625(regime);
                    bencher.iter(|| native_f1ec54ea354e5625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1EC54EA354E5625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1ec54ea354e5625(regime);
                    bencher.iter(|| rust_f1ec54ea354e5625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1EC54EA354E5625.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1ec54ea354e5625(regime);
                    bencher.iter(|| reference_f1ec54ea354e5625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F21F252303B1E542.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f21f252303b1e542(regime);
                    bencher.iter(|| native_f21f252303b1e542(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F21F252303B1E542.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f21f252303b1e542(regime);
                    bencher.iter(|| rust_f21f252303b1e542(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F21F252303B1E542.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f21f252303b1e542(regime);
                    bencher.iter(|| reference_f21f252303b1e542(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F28D17DB10C4FFFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f28d17db10c4fffe(regime);
                    bencher.iter(|| native_f28d17db10c4fffe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F28D17DB10C4FFFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f28d17db10c4fffe(regime);
                    bencher.iter(|| rust_f28d17db10c4fffe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F28D17DB10C4FFFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f28d17db10c4fffe(regime);
                    bencher.iter(|| reference_f28d17db10c4fffe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F58F56E0EFB59FEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f58f56e0efb59fea(regime);
                    bencher.iter(|| native_f58f56e0efb59fea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F58F56E0EFB59FEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f58f56e0efb59fea(regime);
                    bencher.iter(|| rust_f58f56e0efb59fea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F58F56E0EFB59FEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f58f56e0efb59fea(regime);
                    bencher.iter(|| reference_f58f56e0efb59fea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6B38761759FC658.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6b38761759fc658(regime);
                    bencher.iter(|| native_f6b38761759fc658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6B38761759FC658.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6b38761759fc658(regime);
                    bencher.iter(|| rust_f6b38761759fc658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6B38761759FC658.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6b38761759fc658(regime);
                    bencher.iter(|| reference_f6b38761759fc658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F74C23F4488E1071.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f74c23f4488e1071(regime);
                    bencher.iter(|| native_f74c23f4488e1071(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F74C23F4488E1071.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f74c23f4488e1071(regime);
                    bencher.iter(|| rust_f74c23f4488e1071(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F74C23F4488E1071.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f74c23f4488e1071(regime);
                    bencher.iter(|| reference_f74c23f4488e1071(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8B8B08CD0F4C441.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8b8b08cd0f4c441(regime);
                    bencher.iter(|| native_f8b8b08cd0f4c441(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8B8B08CD0F4C441.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8b8b08cd0f4c441(regime);
                    bencher.iter(|| rust_f8b8b08cd0f4c441(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8B8B08CD0F4C441.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8b8b08cd0f4c441(regime);
                    bencher.iter(|| reference_f8b8b08cd0f4c441(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC93FE15CF349F6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc93fe15cf349f6e(regime);
                    bencher.iter(|| native_fc93fe15cf349f6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC93FE15CF349F6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc93fe15cf349f6e(regime);
                    bencher.iter(|| rust_fc93fe15cf349f6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC93FE15CF349F6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc93fe15cf349f6e(regime);
                    bencher.iter(|| reference_fc93fe15cf349f6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5838E27D09B1743.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5838e27d09b1743(regime);
                    bencher.iter(|| native_f5838e27d09b1743(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5838E27D09B1743.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5838e27d09b1743(regime);
                    bencher.iter(|| rust_f5838e27d09b1743(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5838E27D09B1743.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5838e27d09b1743(regime);
                    bencher.iter(|| reference_f5838e27d09b1743(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_50EB85E70C7C542F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_50eb85e70c7c542f(regime);
                    bencher.iter(|| native_50eb85e70c7c542f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50EB85E70C7C542F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50eb85e70c7c542f(regime);
                    bencher.iter(|| rust_50eb85e70c7c542f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50EB85E70C7C542F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50eb85e70c7c542f(regime);
                    bencher.iter(|| reference_50eb85e70c7c542f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B2E1C1A63F7F078.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b2e1c1a63f7f078(regime);
                    bencher.iter(|| native_1b2e1c1a63f7f078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B2E1C1A63F7F078.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b2e1c1a63f7f078(regime);
                    bencher.iter(|| rust_1b2e1c1a63f7f078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B2E1C1A63F7F078.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b2e1c1a63f7f078(regime);
                    bencher.iter(|| reference_1b2e1c1a63f7f078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29EAF23F36F87633.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29eaf23f36f87633(regime);
                    bencher.iter(|| native_29eaf23f36f87633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29EAF23F36F87633.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29eaf23f36f87633(regime);
                    bencher.iter(|| rust_29eaf23f36f87633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29EAF23F36F87633.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29eaf23f36f87633(regime);
                    bencher.iter(|| reference_29eaf23f36f87633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_363AB6409B0572EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_363ab6409b0572ef(regime);
                    bencher.iter(|| native_363ab6409b0572ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_363AB6409B0572EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_363ab6409b0572ef(regime);
                    bencher.iter(|| rust_363ab6409b0572ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_363AB6409B0572EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_363ab6409b0572ef(regime);
                    bencher.iter(|| reference_363ab6409b0572ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37AD5E89CD1E2531.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37ad5e89cd1e2531(regime);
                    bencher.iter(|| native_37ad5e89cd1e2531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37AD5E89CD1E2531.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37ad5e89cd1e2531(regime);
                    bencher.iter(|| rust_37ad5e89cd1e2531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37AD5E89CD1E2531.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37ad5e89cd1e2531(regime);
                    bencher.iter(|| reference_37ad5e89cd1e2531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_513A2FE7DB5CAB66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_513a2fe7db5cab66(regime);
                    bencher.iter(|| native_513a2fe7db5cab66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_513A2FE7DB5CAB66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_513a2fe7db5cab66(regime);
                    bencher.iter(|| rust_513a2fe7db5cab66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_513A2FE7DB5CAB66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_513a2fe7db5cab66(regime);
                    bencher.iter(|| reference_513a2fe7db5cab66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A49B764FB259610.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a49b764fb259610(regime);
                    bencher.iter(|| native_6a49b764fb259610(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A49B764FB259610.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a49b764fb259610(regime);
                    bencher.iter(|| rust_6a49b764fb259610(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A49B764FB259610.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a49b764fb259610(regime);
                    bencher.iter(|| reference_6a49b764fb259610(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D25077FA41EE6C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d25077fa41ee6c9(regime);
                    bencher.iter(|| native_6d25077fa41ee6c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D25077FA41EE6C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d25077fa41ee6c9(regime);
                    bencher.iter(|| rust_6d25077fa41ee6c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D25077FA41EE6C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d25077fa41ee6c9(regime);
                    bencher.iter(|| reference_6d25077fa41ee6c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79955E52A42513C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79955e52a42513c0(regime);
                    bencher.iter(|| native_79955e52a42513c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79955E52A42513C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79955e52a42513c0(regime);
                    bencher.iter(|| rust_79955e52a42513c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79955E52A42513C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79955e52a42513c0(regime);
                    bencher.iter(|| reference_79955e52a42513c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F060A6FE887E2E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f060a6fe887e2e2(regime);
                    bencher.iter(|| native_7f060a6fe887e2e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F060A6FE887E2E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f060a6fe887e2e2(regime);
                    bencher.iter(|| rust_7f060a6fe887e2e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F060A6FE887E2E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f060a6fe887e2e2(regime);
                    bencher.iter(|| reference_7f060a6fe887e2e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B22A1495081000C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b22a1495081000c(regime);
                    bencher.iter(|| native_8b22a1495081000c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B22A1495081000C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b22a1495081000c(regime);
                    bencher.iter(|| rust_8b22a1495081000c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B22A1495081000C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b22a1495081000c(regime);
                    bencher.iter(|| reference_8b22a1495081000c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A0BF1F841C9FC10A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a0bf1f841c9fc10a(regime);
                    bencher.iter(|| native_a0bf1f841c9fc10a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0BF1F841C9FC10A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0bf1f841c9fc10a(regime);
                    bencher.iter(|| rust_a0bf1f841c9fc10a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0BF1F841C9FC10A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0bf1f841c9fc10a(regime);
                    bencher.iter(|| reference_a0bf1f841c9fc10a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B90C4206C667D6E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b90c4206c667d6e8(regime);
                    bencher.iter(|| native_b90c4206c667d6e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B90C4206C667D6E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b90c4206c667d6e8(regime);
                    bencher.iter(|| rust_b90c4206c667d6e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B90C4206C667D6E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b90c4206c667d6e8(regime);
                    bencher.iter(|| reference_b90c4206c667d6e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8D5A63849E9DE36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8d5a63849e9de36(regime);
                    bencher.iter(|| native_d8d5a63849e9de36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8D5A63849E9DE36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8d5a63849e9de36(regime);
                    bencher.iter(|| rust_d8d5a63849e9de36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8D5A63849E9DE36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8d5a63849e9de36(regime);
                    bencher.iter(|| reference_d8d5a63849e9de36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC2C681C376D02AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc2c681c376d02ae(regime);
                    bencher.iter(|| native_dc2c681c376d02ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC2C681C376D02AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc2c681c376d02ae(regime);
                    bencher.iter(|| rust_dc2c681c376d02ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC2C681C376D02AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc2c681c376d02ae(regime);
                    bencher.iter(|| reference_dc2c681c376d02ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE72849331BBB935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de72849331bbb935(regime);
                    bencher.iter(|| native_de72849331bbb935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE72849331BBB935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de72849331bbb935(regime);
                    bencher.iter(|| rust_de72849331bbb935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE72849331BBB935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de72849331bbb935(regime);
                    bencher.iter(|| reference_de72849331bbb935(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E1DCD8BEB4A8FDCD , RUST_E1DCD8BEB4A8FDCD , REFERENCE_E1DCD8BEB4A8FDCD , NATIVE_E45ED82173062250 , RUST_E45ED82173062250 , REFERENCE_E45ED82173062250 , NATIVE_E7BBE2CE3009D293 , RUST_E7BBE2CE3009D293 , REFERENCE_E7BBE2CE3009D293 , NATIVE_E9DACAF6C97AC218 , RUST_E9DACAF6C97AC218 , REFERENCE_E9DACAF6C97AC218 , NATIVE_EE621E7B75422AEB , RUST_EE621E7B75422AEB , REFERENCE_EE621E7B75422AEB , NATIVE_EF6A77EFA58B987F , RUST_EF6A77EFA58B987F , REFERENCE_EF6A77EFA58B987F , NATIVE_F0FFB51A42EC9582 , RUST_F0FFB51A42EC9582 , REFERENCE_F0FFB51A42EC9582 , NATIVE_F1EC54EA354E5625 , RUST_F1EC54EA354E5625 , REFERENCE_F1EC54EA354E5625 , NATIVE_F21F252303B1E542 , RUST_F21F252303B1E542 , REFERENCE_F21F252303B1E542 , NATIVE_F28D17DB10C4FFFE , RUST_F28D17DB10C4FFFE , REFERENCE_F28D17DB10C4FFFE , NATIVE_F58F56E0EFB59FEA , RUST_F58F56E0EFB59FEA , REFERENCE_F58F56E0EFB59FEA , NATIVE_F6B38761759FC658 , RUST_F6B38761759FC658 , REFERENCE_F6B38761759FC658 , NATIVE_F74C23F4488E1071 , RUST_F74C23F4488E1071 , REFERENCE_F74C23F4488E1071 , NATIVE_F8B8B08CD0F4C441 , RUST_F8B8B08CD0F4C441 , REFERENCE_F8B8B08CD0F4C441 , NATIVE_FC93FE15CF349F6E , RUST_FC93FE15CF349F6E , REFERENCE_FC93FE15CF349F6E , NATIVE_F5838E27D09B1743 , RUST_F5838E27D09B1743 , REFERENCE_F5838E27D09B1743 , NATIVE_50EB85E70C7C542F , RUST_50EB85E70C7C542F , REFERENCE_50EB85E70C7C542F , NATIVE_1B2E1C1A63F7F078 , RUST_1B2E1C1A63F7F078 , REFERENCE_1B2E1C1A63F7F078 , NATIVE_29EAF23F36F87633 , RUST_29EAF23F36F87633 , REFERENCE_29EAF23F36F87633 , NATIVE_363AB6409B0572EF , RUST_363AB6409B0572EF , REFERENCE_363AB6409B0572EF , NATIVE_37AD5E89CD1E2531 , RUST_37AD5E89CD1E2531 , REFERENCE_37AD5E89CD1E2531 , NATIVE_513A2FE7DB5CAB66 , RUST_513A2FE7DB5CAB66 , REFERENCE_513A2FE7DB5CAB66 , NATIVE_6A49B764FB259610 , RUST_6A49B764FB259610 , REFERENCE_6A49B764FB259610 , NATIVE_6D25077FA41EE6C9 , RUST_6D25077FA41EE6C9 , REFERENCE_6D25077FA41EE6C9 , NATIVE_79955E52A42513C0 , RUST_79955E52A42513C0 , REFERENCE_79955E52A42513C0 , NATIVE_7F060A6FE887E2E2 , RUST_7F060A6FE887E2E2 , REFERENCE_7F060A6FE887E2E2 , NATIVE_8B22A1495081000C , RUST_8B22A1495081000C , REFERENCE_8B22A1495081000C , NATIVE_A0BF1F841C9FC10A , RUST_A0BF1F841C9FC10A , REFERENCE_A0BF1F841C9FC10A , NATIVE_B90C4206C667D6E8 , RUST_B90C4206C667D6E8 , REFERENCE_B90C4206C667D6E8 , NATIVE_D8D5A63849E9DE36 , RUST_D8D5A63849E9DE36 , REFERENCE_D8D5A63849E9DE36 , NATIVE_DC2C681C376D02AE , RUST_DC2C681C376D02AE , REFERENCE_DC2C681C376D02AE , NATIVE_DE72849331BBB935 , RUST_DE72849331BBB935 , REFERENCE_DE72849331BBB935] , } , } ,);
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
