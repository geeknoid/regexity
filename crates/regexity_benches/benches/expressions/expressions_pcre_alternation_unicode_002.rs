//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_002";
regexity::regex!(
    Native0,
    "(HonorBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(HonorBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(Thunderbird)/(\\d+)\\.(\\d+)(?:\\.(\\d+(?:pre|))|)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(Thunderbird)/(\\d+)\\.(\\d+)(?:\\.(\\d+(?:pre|))|)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(OculusBrowser)/(\\d+)\\.(\\d+)(?:\\.([0-9\\-]+)|)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(OculusBrowser)/(\\d+)\\.(\\d+)(?:\\.([0-9\\-]+)|)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(Silk)/(\\d+)\\.(\\d+)(?:\\.([0-9\\-]+)|)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(Silk)/(\\d+)\\.(\\d+)(?:\\.([0-9\\-]+)|)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(SznProhlizec)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(SznProhlizec)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(MicroMessenger)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(MicroMessenger)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(Lotus-Notes)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(Lotus-Notes)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(RecipeRadar)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(RecipeRadar)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(SailfishBrowser)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(SailfishBrowser)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(Puffin)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(Puffin)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(R2Client)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(R2Client)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(AncestryAndroid)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(AncestryAndroid)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(Airmail) (\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(Airmail) (\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(DAVdroid)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(DAVdroid)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(MxBrowser)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(MxBrowser)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(coc_coc_browser)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(coc_coc_browser)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(Ladybird)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(Ladybird)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(OPX)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(OPX)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(PaleMoon)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(PaleMoon)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(OPT)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(OPT)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(arcgisearth)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(arcgisearth)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(Version)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|).{0,100}Safari/",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(Version)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|).{0,100}Safari/",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(ESPN) Radio (\\d+)\\.(\\d+)(?:\\.(\\d+)|) ?(?:rv:(\\d+)|) ",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(ESPN) Radio (\\d+)\\.(\\d+)(?:\\.(\\d+)|) ?(?:rv:(\\d+)|) ",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(rekonq)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|) Safari",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(rekonq)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|) Safari",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(amarok)/(\\d+)\\.(\\d+|)\\.?(\\d+|)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(amarok)/(\\d+)\\.(\\d+|)\\.?(\\d+|)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(AppleWebKit)/(\\d+)(?:\\.(\\d+)|)\\+ .{0,200} Safari",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(AppleWebKit)/(\\d+)(?:\\.(\\d+)|)\\+ .{0,200} Safari",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(MullvadBrowser)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(MullvadBrowser)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(Instabridge)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(Instabridge)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(Vivaldi)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(Vivaldi)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(Espial)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(Espial)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(Ecosia) android@(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(Ecosia) android@(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(CriOS)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(CriOS)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1980usize,
        id: "e4cfb16d5d0b40cb",
        pattern: "(HonorBrowser)/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2187usize,
        id: "879806fe253f8f47",
        pattern: "(Thunderbird)/(\\d+)\\.(\\d+)(?:\\.(\\d+(?:pre|))|)",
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
        index: 2067usize,
        id: "5cd06f483a945c13",
        pattern: "(OculusBrowser)/(\\d+)\\.(\\d+)(?:\\.([0-9\\-]+)|)",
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
        index: 2163usize,
        id: "e923fc73ff84509d",
        pattern: "(Silk)/(\\d+)\\.(\\d+)(?:\\.([0-9\\-]+)|)",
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
        index: 2177usize,
        id: "0958ae8266c94aa4",
        pattern: "(SznProhlizec)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2027usize,
        id: "322ae90291598f18",
        pattern: "(MicroMessenger)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2017usize,
        id: "3bd34deaea69ae5e",
        pattern: "(Lotus-Notes)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2129usize,
        id: "5ab2348aebdff327",
        pattern: "(RecipeRadar)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2151usize,
        id: "5ac818a75b605218",
        pattern: "(SailfishBrowser)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2107usize,
        id: "75eb0ea662d925fb",
        pattern: "(Puffin)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2123usize,
        id: "7b554df7c7e93a7c",
        pattern: "(R2Client)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 1817usize,
        id: "8a999ab9d8fd0781",
        pattern: "(AncestryAndroid)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 1815usize,
        id: "9b915602bc80c70b",
        pattern: "(Airmail) (\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 1912usize,
        id: "a30bf096d8ba62b4",
        pattern: "(DAVdroid)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2033usize,
        id: "afefe681ef7b7502",
        pattern: "(MxBrowser)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 3024usize,
        id: "d1ca0beaab227e35",
        pattern: "(coc_coc_browser)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2007usize,
        id: "d3f17b7daf3def50",
        pattern: "(Ladybird)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2062usize,
        id: "ee42814d0621cd04",
        pattern: "(OPX)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2085usize,
        id: "ee584c06772b00b2",
        pattern: "(PaleMoon)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2061usize,
        id: "f7cfc3b125a27ed0",
        pattern: "(OPT)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 3003usize,
        id: "fceef275443a2e9e",
        pattern: "(arcgisearth)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 2228usize,
        id: "b0a3ba5a5eee71a5",
        pattern: "(Version)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|).{0,100}Safari/",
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
        index: 1922usize,
        id: "c0c2b04d74275f6c",
        pattern: "(ESPN) Radio (\\d+)\\.(\\d+)(?:\\.(\\d+)|) ?(?:rv:(\\d+)|) ",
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
        index: 3177usize,
        id: "b006cfe7b33ec90b",
        pattern: "(rekonq)/(\\d+)\\.(\\d+)(?:\\.(\\d+)|) Safari",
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
        index: 2997usize,
        id: "436aa9f168c59871",
        pattern: "(amarok)/(\\d+)\\.(\\d+|)\\.?(\\d+|)",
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
        index: 1831usize,
        id: "0009621aefc2f22c",
        pattern: "(AppleWebKit)/(\\d+)(?:\\.(\\d+)|)\\+ .{0,200} Safari",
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
        index: 2031usize,
        id: "2c3fd371eb90c410",
        pattern: "(MullvadBrowser)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 1987usize,
        id: "bdd499fdf1e2665d",
        pattern: "(Instabridge)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 2230usize,
        id: "cc0ac9c3666c2bea",
        pattern: "(Vivaldi)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 1931usize,
        id: "d179309f25d0981b",
        pattern: "(Espial)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 1925usize,
        id: "3fe89008004b636b",
        pattern: "(Ecosia) android@(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 1904usize,
        id: "4ab9ddabcc18e78b",
        pattern: "(CriOS)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
    fn setup_native_e4cfb16d5d0b40cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4CFB16D5D0B40CB,
        GROUP_NAME,
        "count_pcre_honorbrowser_d_d_d_e4cfb16d5d0b40cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4cfb16d5d0b40cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4cfb16d5d0b40cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4cfb16d5d0b40cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4cfb16d5d0b40cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4cfb16d5d0b40cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4cfb16d5d0b40cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4cfb16d5d0b40cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4cfb16d5d0b40cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4cfb16d5d0b40cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4cfb16d5d0b40cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4cfb16d5d0b40cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4cfb16d5d0b40cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4cfb16d5d0b40cb)]
    fn native_e4cfb16d5d0b40cb(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4cfb16d5d0b40cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4cfb16d5d0b40cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4CFB16D5D0B40CB,
        GROUP_NAME,
        "count_rust_honorbrowser_d_d_d_e4cfb16d5d0b40cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4cfb16d5d0b40cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4cfb16d5d0b40cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4cfb16d5d0b40cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4cfb16d5d0b40cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4cfb16d5d0b40cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4cfb16d5d0b40cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4cfb16d5d0b40cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4cfb16d5d0b40cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4cfb16d5d0b40cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4cfb16d5d0b40cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4cfb16d5d0b40cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4cfb16d5d0b40cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4cfb16d5d0b40cb)]
    fn rust_e4cfb16d5d0b40cb(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4cfb16d5d0b40cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4cfb16d5d0b40cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4CFB16D5D0B40CB,
        GROUP_NAME,
        "count_rust_honorbrowser_d_d_d_e4cfb16d5d0b40cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4cfb16d5d0b40cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4cfb16d5d0b40cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4cfb16d5d0b40cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4cfb16d5d0b40cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4cfb16d5d0b40cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4cfb16d5d0b40cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4cfb16d5d0b40cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4cfb16d5d0b40cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4cfb16d5d0b40cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4cfb16d5d0b40cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4cfb16d5d0b40cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4cfb16d5d0b40cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4cfb16d5d0b40cb)]
    fn reference_e4cfb16d5d0b40cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4cfb16d5d0b40cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_879806fe253f8f47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_879806FE253F8F47,
        GROUP_NAME,
        "count_pcre_thunderbird_d_d_d_879806fe253f8f47"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_879806fe253f8f47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_879806fe253f8f47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_879806fe253f8f47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_879806fe253f8f47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_879806fe253f8f47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_879806fe253f8f47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_879806fe253f8f47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_879806fe253f8f47)]
    #[bench::space_run(args = (8usize), setup = setup_native_879806fe253f8f47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_879806fe253f8f47)]
    #[bench::alternating(args = (10usize), setup = setup_native_879806fe253f8f47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_879806fe253f8f47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_879806fe253f8f47)]
    fn native_879806fe253f8f47(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_879806fe253f8f47"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_879806fe253f8f47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_879806FE253F8F47,
        GROUP_NAME,
        "count_rust_thunderbird_d_d_d_879806fe253f8f47"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_879806fe253f8f47)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_879806fe253f8f47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_879806fe253f8f47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_879806fe253f8f47)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_879806fe253f8f47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_879806fe253f8f47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_879806fe253f8f47)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_879806fe253f8f47)]
    #[bench::space_run(args = (8usize), setup = setup_rust_879806fe253f8f47)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_879806fe253f8f47)]
    #[bench::alternating(args = (10usize), setup = setup_rust_879806fe253f8f47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_879806fe253f8f47)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_879806fe253f8f47)]
    fn rust_879806fe253f8f47(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_879806fe253f8f47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_879806fe253f8f47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_879806FE253F8F47,
        GROUP_NAME,
        "count_rust_thunderbird_d_d_d_879806fe253f8f47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_879806fe253f8f47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_879806fe253f8f47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_879806fe253f8f47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_879806fe253f8f47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_879806fe253f8f47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_879806fe253f8f47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_879806fe253f8f47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_879806fe253f8f47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_879806fe253f8f47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_879806fe253f8f47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_879806fe253f8f47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_879806fe253f8f47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_879806fe253f8f47)]
    fn reference_879806fe253f8f47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_879806fe253f8f47"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5cd06f483a945c13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5CD06F483A945C13,
        GROUP_NAME,
        "count_pcre_oculusbrowser_d_d_0_5cd06f483a945c13"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5cd06f483a945c13)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5cd06f483a945c13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5cd06f483a945c13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5cd06f483a945c13)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5cd06f483a945c13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5cd06f483a945c13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5cd06f483a945c13)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5cd06f483a945c13)]
    #[bench::space_run(args = (8usize), setup = setup_native_5cd06f483a945c13)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5cd06f483a945c13)]
    #[bench::alternating(args = (10usize), setup = setup_native_5cd06f483a945c13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5cd06f483a945c13)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5cd06f483a945c13)]
    fn native_5cd06f483a945c13(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5cd06f483a945c13"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cd06f483a945c13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CD06F483A945C13,
        GROUP_NAME,
        "count_rust_oculusbrowser_d_d_0_5cd06f483a945c13"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5cd06f483a945c13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cd06f483a945c13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cd06f483a945c13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cd06f483a945c13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cd06f483a945c13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cd06f483a945c13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cd06f483a945c13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cd06f483a945c13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cd06f483a945c13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cd06f483a945c13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cd06f483a945c13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cd06f483a945c13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cd06f483a945c13)]
    fn rust_5cd06f483a945c13(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cd06f483a945c13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cd06f483a945c13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CD06F483A945C13,
        GROUP_NAME,
        "count_rust_oculusbrowser_d_d_0_5cd06f483a945c13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cd06f483a945c13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cd06f483a945c13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cd06f483a945c13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cd06f483a945c13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cd06f483a945c13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cd06f483a945c13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cd06f483a945c13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cd06f483a945c13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cd06f483a945c13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cd06f483a945c13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cd06f483a945c13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cd06f483a945c13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cd06f483a945c13)]
    fn reference_5cd06f483a945c13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cd06f483a945c13"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e923fc73ff84509d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E923FC73FF84509D,
        GROUP_NAME,
        "count_pcre_silk_d_d_0_e923fc73ff84509d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e923fc73ff84509d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e923fc73ff84509d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e923fc73ff84509d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e923fc73ff84509d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e923fc73ff84509d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e923fc73ff84509d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e923fc73ff84509d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e923fc73ff84509d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e923fc73ff84509d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e923fc73ff84509d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e923fc73ff84509d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e923fc73ff84509d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e923fc73ff84509d)]
    fn native_e923fc73ff84509d(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e923fc73ff84509d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e923fc73ff84509d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E923FC73FF84509D,
        GROUP_NAME,
        "count_rust_silk_d_d_0_e923fc73ff84509d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e923fc73ff84509d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e923fc73ff84509d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e923fc73ff84509d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e923fc73ff84509d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e923fc73ff84509d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e923fc73ff84509d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e923fc73ff84509d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e923fc73ff84509d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e923fc73ff84509d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e923fc73ff84509d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e923fc73ff84509d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e923fc73ff84509d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e923fc73ff84509d)]
    fn rust_e923fc73ff84509d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e923fc73ff84509d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e923fc73ff84509d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E923FC73FF84509D,
        GROUP_NAME,
        "count_rust_silk_d_d_0_e923fc73ff84509d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e923fc73ff84509d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e923fc73ff84509d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e923fc73ff84509d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e923fc73ff84509d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e923fc73ff84509d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e923fc73ff84509d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e923fc73ff84509d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e923fc73ff84509d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e923fc73ff84509d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e923fc73ff84509d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e923fc73ff84509d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e923fc73ff84509d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e923fc73ff84509d)]
    fn reference_e923fc73ff84509d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e923fc73ff84509d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0958ae8266c94aa4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0958AE8266C94AA4,
        GROUP_NAME,
        "count_pcre_sznprohlizec_d_d_d_0958ae8266c94aa4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0958ae8266c94aa4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0958ae8266c94aa4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0958ae8266c94aa4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0958ae8266c94aa4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0958ae8266c94aa4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0958ae8266c94aa4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0958ae8266c94aa4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0958ae8266c94aa4)]
    #[bench::space_run(args = (8usize), setup = setup_native_0958ae8266c94aa4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0958ae8266c94aa4)]
    #[bench::alternating(args = (10usize), setup = setup_native_0958ae8266c94aa4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0958ae8266c94aa4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0958ae8266c94aa4)]
    fn native_0958ae8266c94aa4(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0958ae8266c94aa4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0958ae8266c94aa4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0958AE8266C94AA4,
        GROUP_NAME,
        "count_rust_sznprohlizec_d_d_d_0958ae8266c94aa4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0958ae8266c94aa4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0958ae8266c94aa4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0958ae8266c94aa4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0958ae8266c94aa4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0958ae8266c94aa4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0958ae8266c94aa4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0958ae8266c94aa4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0958ae8266c94aa4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0958ae8266c94aa4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0958ae8266c94aa4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0958ae8266c94aa4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0958ae8266c94aa4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0958ae8266c94aa4)]
    fn rust_0958ae8266c94aa4(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0958ae8266c94aa4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0958ae8266c94aa4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0958AE8266C94AA4,
        GROUP_NAME,
        "count_rust_sznprohlizec_d_d_d_0958ae8266c94aa4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0958ae8266c94aa4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0958ae8266c94aa4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0958ae8266c94aa4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0958ae8266c94aa4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0958ae8266c94aa4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0958ae8266c94aa4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0958ae8266c94aa4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0958ae8266c94aa4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0958ae8266c94aa4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0958ae8266c94aa4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0958ae8266c94aa4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0958ae8266c94aa4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0958ae8266c94aa4)]
    fn reference_0958ae8266c94aa4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0958ae8266c94aa4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_322ae90291598f18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_322AE90291598F18,
        GROUP_NAME,
        "count_pcre_micromessenger_d_d_d_322ae90291598f18"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_322ae90291598f18)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_322ae90291598f18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_322ae90291598f18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_322ae90291598f18)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_322ae90291598f18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_322ae90291598f18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_322ae90291598f18)]
    #[bench::zero_run(args = (7usize), setup = setup_native_322ae90291598f18)]
    #[bench::space_run(args = (8usize), setup = setup_native_322ae90291598f18)]
    #[bench::newline_run(args = (9usize), setup = setup_native_322ae90291598f18)]
    #[bench::alternating(args = (10usize), setup = setup_native_322ae90291598f18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_322ae90291598f18)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_322ae90291598f18)]
    fn native_322ae90291598f18(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_322ae90291598f18"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_322ae90291598f18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_322AE90291598F18,
        GROUP_NAME,
        "count_rust_micromessenger_d_d_d_322ae90291598f18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_322ae90291598f18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_322ae90291598f18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_322ae90291598f18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_322ae90291598f18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_322ae90291598f18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_322ae90291598f18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_322ae90291598f18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_322ae90291598f18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_322ae90291598f18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_322ae90291598f18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_322ae90291598f18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_322ae90291598f18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_322ae90291598f18)]
    fn rust_322ae90291598f18(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_322ae90291598f18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_322ae90291598f18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_322AE90291598F18,
        GROUP_NAME,
        "count_rust_micromessenger_d_d_d_322ae90291598f18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_322ae90291598f18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_322ae90291598f18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_322ae90291598f18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_322ae90291598f18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_322ae90291598f18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_322ae90291598f18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_322ae90291598f18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_322ae90291598f18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_322ae90291598f18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_322ae90291598f18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_322ae90291598f18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_322ae90291598f18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_322ae90291598f18)]
    fn reference_322ae90291598f18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_322ae90291598f18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3bd34deaea69ae5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3BD34DEAEA69AE5E,
        GROUP_NAME,
        "count_pcre_lotus_notes_d_d_3bd34deaea69ae5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3bd34deaea69ae5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3bd34deaea69ae5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3bd34deaea69ae5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3bd34deaea69ae5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3bd34deaea69ae5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3bd34deaea69ae5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3bd34deaea69ae5e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3bd34deaea69ae5e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3bd34deaea69ae5e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3bd34deaea69ae5e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3bd34deaea69ae5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3bd34deaea69ae5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3bd34deaea69ae5e)]
    fn native_3bd34deaea69ae5e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3bd34deaea69ae5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3bd34deaea69ae5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3BD34DEAEA69AE5E,
        GROUP_NAME,
        "count_rust_lotus_notes_d_d_3bd34deaea69ae5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3bd34deaea69ae5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3bd34deaea69ae5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3bd34deaea69ae5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3bd34deaea69ae5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3bd34deaea69ae5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3bd34deaea69ae5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3bd34deaea69ae5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3bd34deaea69ae5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3bd34deaea69ae5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3bd34deaea69ae5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3bd34deaea69ae5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3bd34deaea69ae5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3bd34deaea69ae5e)]
    fn rust_3bd34deaea69ae5e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3bd34deaea69ae5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3bd34deaea69ae5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BD34DEAEA69AE5E,
        GROUP_NAME,
        "count_rust_lotus_notes_d_d_3bd34deaea69ae5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3bd34deaea69ae5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3bd34deaea69ae5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3bd34deaea69ae5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3bd34deaea69ae5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3bd34deaea69ae5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3bd34deaea69ae5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3bd34deaea69ae5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3bd34deaea69ae5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3bd34deaea69ae5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3bd34deaea69ae5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3bd34deaea69ae5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3bd34deaea69ae5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3bd34deaea69ae5e)]
    fn reference_3bd34deaea69ae5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3bd34deaea69ae5e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ab2348aebdff327(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5AB2348AEBDFF327,
        GROUP_NAME,
        "count_pcre_reciperadar_d_d_d_5ab2348aebdff327"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ab2348aebdff327)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ab2348aebdff327)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ab2348aebdff327)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ab2348aebdff327)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ab2348aebdff327)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ab2348aebdff327)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ab2348aebdff327)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ab2348aebdff327)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ab2348aebdff327)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ab2348aebdff327)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ab2348aebdff327)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ab2348aebdff327)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ab2348aebdff327)]
    fn native_5ab2348aebdff327(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ab2348aebdff327"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ab2348aebdff327(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AB2348AEBDFF327,
        GROUP_NAME,
        "count_rust_reciperadar_d_d_d_5ab2348aebdff327"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ab2348aebdff327)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ab2348aebdff327)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ab2348aebdff327)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ab2348aebdff327)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ab2348aebdff327)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ab2348aebdff327)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ab2348aebdff327)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ab2348aebdff327)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ab2348aebdff327)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ab2348aebdff327)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ab2348aebdff327)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ab2348aebdff327)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ab2348aebdff327)]
    fn rust_5ab2348aebdff327(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ab2348aebdff327"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ab2348aebdff327(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AB2348AEBDFF327,
        GROUP_NAME,
        "count_rust_reciperadar_d_d_d_5ab2348aebdff327"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ab2348aebdff327)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ab2348aebdff327)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ab2348aebdff327)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ab2348aebdff327)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ab2348aebdff327)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ab2348aebdff327)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ab2348aebdff327)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ab2348aebdff327)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ab2348aebdff327)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ab2348aebdff327)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ab2348aebdff327)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ab2348aebdff327)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ab2348aebdff327)]
    fn reference_5ab2348aebdff327(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ab2348aebdff327"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ac818a75b605218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5AC818A75B605218,
        GROUP_NAME,
        "count_pcre_sailfishbrowser_d_d_d_5ac818a75b605218"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ac818a75b605218)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ac818a75b605218)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ac818a75b605218)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ac818a75b605218)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ac818a75b605218)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ac818a75b605218)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ac818a75b605218)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ac818a75b605218)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ac818a75b605218)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ac818a75b605218)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ac818a75b605218)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ac818a75b605218)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ac818a75b605218)]
    fn native_5ac818a75b605218(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ac818a75b605218"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ac818a75b605218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AC818A75B605218,
        GROUP_NAME,
        "count_rust_sailfishbrowser_d_d_d_5ac818a75b605218"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ac818a75b605218)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ac818a75b605218)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ac818a75b605218)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ac818a75b605218)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ac818a75b605218)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ac818a75b605218)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ac818a75b605218)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ac818a75b605218)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ac818a75b605218)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ac818a75b605218)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ac818a75b605218)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ac818a75b605218)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ac818a75b605218)]
    fn rust_5ac818a75b605218(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ac818a75b605218"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ac818a75b605218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AC818A75B605218,
        GROUP_NAME,
        "count_rust_sailfishbrowser_d_d_d_5ac818a75b605218"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ac818a75b605218)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ac818a75b605218)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ac818a75b605218)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ac818a75b605218)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ac818a75b605218)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ac818a75b605218)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ac818a75b605218)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ac818a75b605218)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ac818a75b605218)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ac818a75b605218)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ac818a75b605218)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ac818a75b605218)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ac818a75b605218)]
    fn reference_5ac818a75b605218(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ac818a75b605218"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75eb0ea662d925fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75EB0EA662D925FB,
        GROUP_NAME,
        "count_pcre_puffin_d_d_d_75eb0ea662d925fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75eb0ea662d925fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75eb0ea662d925fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75eb0ea662d925fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75eb0ea662d925fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75eb0ea662d925fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75eb0ea662d925fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75eb0ea662d925fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75eb0ea662d925fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_75eb0ea662d925fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75eb0ea662d925fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_75eb0ea662d925fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75eb0ea662d925fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75eb0ea662d925fb)]
    fn native_75eb0ea662d925fb(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75eb0ea662d925fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75eb0ea662d925fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75EB0EA662D925FB,
        GROUP_NAME,
        "count_rust_puffin_d_d_d_75eb0ea662d925fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75eb0ea662d925fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75eb0ea662d925fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75eb0ea662d925fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75eb0ea662d925fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75eb0ea662d925fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75eb0ea662d925fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75eb0ea662d925fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75eb0ea662d925fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75eb0ea662d925fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75eb0ea662d925fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75eb0ea662d925fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75eb0ea662d925fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75eb0ea662d925fb)]
    fn rust_75eb0ea662d925fb(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75eb0ea662d925fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75eb0ea662d925fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75EB0EA662D925FB,
        GROUP_NAME,
        "count_rust_puffin_d_d_d_75eb0ea662d925fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75eb0ea662d925fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75eb0ea662d925fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75eb0ea662d925fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75eb0ea662d925fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75eb0ea662d925fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75eb0ea662d925fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75eb0ea662d925fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75eb0ea662d925fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75eb0ea662d925fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75eb0ea662d925fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75eb0ea662d925fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75eb0ea662d925fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75eb0ea662d925fb)]
    fn reference_75eb0ea662d925fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75eb0ea662d925fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b554df7c7e93a7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B554DF7C7E93A7C,
        GROUP_NAME,
        "count_pcre_r2client_d_d_d_7b554df7c7e93a7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b554df7c7e93a7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b554df7c7e93a7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b554df7c7e93a7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b554df7c7e93a7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b554df7c7e93a7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b554df7c7e93a7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b554df7c7e93a7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b554df7c7e93a7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b554df7c7e93a7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b554df7c7e93a7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b554df7c7e93a7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b554df7c7e93a7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b554df7c7e93a7c)]
    fn native_7b554df7c7e93a7c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b554df7c7e93a7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b554df7c7e93a7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B554DF7C7E93A7C,
        GROUP_NAME,
        "count_rust_r2client_d_d_d_7b554df7c7e93a7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b554df7c7e93a7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b554df7c7e93a7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b554df7c7e93a7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b554df7c7e93a7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b554df7c7e93a7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b554df7c7e93a7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b554df7c7e93a7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b554df7c7e93a7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b554df7c7e93a7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b554df7c7e93a7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b554df7c7e93a7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b554df7c7e93a7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b554df7c7e93a7c)]
    fn rust_7b554df7c7e93a7c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b554df7c7e93a7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b554df7c7e93a7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B554DF7C7E93A7C,
        GROUP_NAME,
        "count_rust_r2client_d_d_d_7b554df7c7e93a7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b554df7c7e93a7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b554df7c7e93a7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b554df7c7e93a7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b554df7c7e93a7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b554df7c7e93a7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b554df7c7e93a7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b554df7c7e93a7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b554df7c7e93a7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b554df7c7e93a7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b554df7c7e93a7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b554df7c7e93a7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b554df7c7e93a7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b554df7c7e93a7c)]
    fn reference_7b554df7c7e93a7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b554df7c7e93a7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a999ab9d8fd0781(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A999AB9D8FD0781,
        GROUP_NAME,
        "count_pcre_ancestryandroid_d_d_d_8a999ab9d8fd0781"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a999ab9d8fd0781)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a999ab9d8fd0781)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a999ab9d8fd0781)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a999ab9d8fd0781)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a999ab9d8fd0781)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a999ab9d8fd0781)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a999ab9d8fd0781)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a999ab9d8fd0781)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a999ab9d8fd0781)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a999ab9d8fd0781)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a999ab9d8fd0781)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a999ab9d8fd0781)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a999ab9d8fd0781)]
    fn native_8a999ab9d8fd0781(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a999ab9d8fd0781"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a999ab9d8fd0781(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A999AB9D8FD0781,
        GROUP_NAME,
        "count_rust_ancestryandroid_d_d_d_8a999ab9d8fd0781"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a999ab9d8fd0781)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a999ab9d8fd0781)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a999ab9d8fd0781)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a999ab9d8fd0781)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a999ab9d8fd0781)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a999ab9d8fd0781)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a999ab9d8fd0781)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a999ab9d8fd0781)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a999ab9d8fd0781)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a999ab9d8fd0781)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a999ab9d8fd0781)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a999ab9d8fd0781)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a999ab9d8fd0781)]
    fn rust_8a999ab9d8fd0781(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a999ab9d8fd0781"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a999ab9d8fd0781(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A999AB9D8FD0781,
        GROUP_NAME,
        "count_rust_ancestryandroid_d_d_d_8a999ab9d8fd0781"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a999ab9d8fd0781)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a999ab9d8fd0781)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a999ab9d8fd0781)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a999ab9d8fd0781)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a999ab9d8fd0781)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a999ab9d8fd0781)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a999ab9d8fd0781)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a999ab9d8fd0781)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a999ab9d8fd0781)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a999ab9d8fd0781)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a999ab9d8fd0781)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a999ab9d8fd0781)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a999ab9d8fd0781)]
    fn reference_8a999ab9d8fd0781(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a999ab9d8fd0781"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b915602bc80c70b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9B915602BC80C70B,
        GROUP_NAME,
        "count_pcre_airmail_d_d_d_9b915602bc80c70b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9b915602bc80c70b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b915602bc80c70b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b915602bc80c70b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b915602bc80c70b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b915602bc80c70b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b915602bc80c70b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b915602bc80c70b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b915602bc80c70b)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b915602bc80c70b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b915602bc80c70b)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b915602bc80c70b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b915602bc80c70b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b915602bc80c70b)]
    fn native_9b915602bc80c70b(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b915602bc80c70b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b915602bc80c70b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B915602BC80C70B,
        GROUP_NAME,
        "count_rust_airmail_d_d_d_9b915602bc80c70b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b915602bc80c70b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b915602bc80c70b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b915602bc80c70b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b915602bc80c70b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b915602bc80c70b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b915602bc80c70b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b915602bc80c70b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b915602bc80c70b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b915602bc80c70b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b915602bc80c70b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b915602bc80c70b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b915602bc80c70b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b915602bc80c70b)]
    fn rust_9b915602bc80c70b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b915602bc80c70b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b915602bc80c70b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B915602BC80C70B,
        GROUP_NAME,
        "count_rust_airmail_d_d_d_9b915602bc80c70b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b915602bc80c70b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b915602bc80c70b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b915602bc80c70b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b915602bc80c70b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b915602bc80c70b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b915602bc80c70b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b915602bc80c70b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b915602bc80c70b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b915602bc80c70b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b915602bc80c70b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b915602bc80c70b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b915602bc80c70b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b915602bc80c70b)]
    fn reference_9b915602bc80c70b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b915602bc80c70b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a30bf096d8ba62b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A30BF096D8BA62B4,
        GROUP_NAME,
        "count_pcre_davdroid_d_d_d_a30bf096d8ba62b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a30bf096d8ba62b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a30bf096d8ba62b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a30bf096d8ba62b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a30bf096d8ba62b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a30bf096d8ba62b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a30bf096d8ba62b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a30bf096d8ba62b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a30bf096d8ba62b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_a30bf096d8ba62b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a30bf096d8ba62b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_a30bf096d8ba62b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a30bf096d8ba62b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a30bf096d8ba62b4)]
    fn native_a30bf096d8ba62b4(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a30bf096d8ba62b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a30bf096d8ba62b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A30BF096D8BA62B4,
        GROUP_NAME,
        "count_rust_davdroid_d_d_d_a30bf096d8ba62b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a30bf096d8ba62b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a30bf096d8ba62b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a30bf096d8ba62b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a30bf096d8ba62b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a30bf096d8ba62b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a30bf096d8ba62b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a30bf096d8ba62b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a30bf096d8ba62b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a30bf096d8ba62b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a30bf096d8ba62b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a30bf096d8ba62b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a30bf096d8ba62b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a30bf096d8ba62b4)]
    fn rust_a30bf096d8ba62b4(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a30bf096d8ba62b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a30bf096d8ba62b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A30BF096D8BA62B4,
        GROUP_NAME,
        "count_rust_davdroid_d_d_d_a30bf096d8ba62b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a30bf096d8ba62b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a30bf096d8ba62b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a30bf096d8ba62b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a30bf096d8ba62b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a30bf096d8ba62b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a30bf096d8ba62b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a30bf096d8ba62b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a30bf096d8ba62b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a30bf096d8ba62b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a30bf096d8ba62b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a30bf096d8ba62b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a30bf096d8ba62b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a30bf096d8ba62b4)]
    fn reference_a30bf096d8ba62b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a30bf096d8ba62b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afefe681ef7b7502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFEFE681EF7B7502,
        GROUP_NAME,
        "count_pcre_mxbrowser_d_d_d_afefe681ef7b7502"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afefe681ef7b7502)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afefe681ef7b7502)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afefe681ef7b7502)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afefe681ef7b7502)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afefe681ef7b7502)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afefe681ef7b7502)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afefe681ef7b7502)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afefe681ef7b7502)]
    #[bench::space_run(args = (8usize), setup = setup_native_afefe681ef7b7502)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afefe681ef7b7502)]
    #[bench::alternating(args = (10usize), setup = setup_native_afefe681ef7b7502)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afefe681ef7b7502)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afefe681ef7b7502)]
    fn native_afefe681ef7b7502(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afefe681ef7b7502"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afefe681ef7b7502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFEFE681EF7B7502,
        GROUP_NAME,
        "count_rust_mxbrowser_d_d_d_afefe681ef7b7502"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afefe681ef7b7502)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afefe681ef7b7502)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afefe681ef7b7502)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afefe681ef7b7502)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afefe681ef7b7502)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afefe681ef7b7502)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afefe681ef7b7502)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afefe681ef7b7502)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afefe681ef7b7502)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afefe681ef7b7502)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afefe681ef7b7502)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afefe681ef7b7502)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afefe681ef7b7502)]
    fn rust_afefe681ef7b7502(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afefe681ef7b7502"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afefe681ef7b7502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFEFE681EF7B7502,
        GROUP_NAME,
        "count_rust_mxbrowser_d_d_d_afefe681ef7b7502"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afefe681ef7b7502)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afefe681ef7b7502)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afefe681ef7b7502)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afefe681ef7b7502)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afefe681ef7b7502)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afefe681ef7b7502)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afefe681ef7b7502)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afefe681ef7b7502)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afefe681ef7b7502)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afefe681ef7b7502)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afefe681ef7b7502)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afefe681ef7b7502)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afefe681ef7b7502)]
    fn reference_afefe681ef7b7502(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afefe681ef7b7502"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d1ca0beaab227e35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D1CA0BEAAB227E35,
        GROUP_NAME,
        "count_pcre_coc_coc_browser_d_d1ca0beaab227e35"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d1ca0beaab227e35)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d1ca0beaab227e35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d1ca0beaab227e35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d1ca0beaab227e35)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d1ca0beaab227e35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d1ca0beaab227e35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d1ca0beaab227e35)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d1ca0beaab227e35)]
    #[bench::space_run(args = (8usize), setup = setup_native_d1ca0beaab227e35)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d1ca0beaab227e35)]
    #[bench::alternating(args = (10usize), setup = setup_native_d1ca0beaab227e35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d1ca0beaab227e35)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d1ca0beaab227e35)]
    fn native_d1ca0beaab227e35(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d1ca0beaab227e35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1ca0beaab227e35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1CA0BEAAB227E35,
        GROUP_NAME,
        "count_rust_coc_coc_browser_d_d1ca0beaab227e35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1ca0beaab227e35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1ca0beaab227e35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1ca0beaab227e35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1ca0beaab227e35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1ca0beaab227e35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1ca0beaab227e35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1ca0beaab227e35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1ca0beaab227e35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1ca0beaab227e35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1ca0beaab227e35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1ca0beaab227e35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1ca0beaab227e35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1ca0beaab227e35)]
    fn rust_d1ca0beaab227e35(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1ca0beaab227e35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1ca0beaab227e35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1CA0BEAAB227E35,
        GROUP_NAME,
        "count_rust_coc_coc_browser_d_d1ca0beaab227e35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1ca0beaab227e35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1ca0beaab227e35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1ca0beaab227e35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1ca0beaab227e35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1ca0beaab227e35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1ca0beaab227e35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1ca0beaab227e35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1ca0beaab227e35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1ca0beaab227e35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1ca0beaab227e35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1ca0beaab227e35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1ca0beaab227e35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1ca0beaab227e35)]
    fn reference_d1ca0beaab227e35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1ca0beaab227e35"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3f17b7daf3def50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3F17B7DAF3DEF50,
        GROUP_NAME,
        "count_pcre_ladybird_d_d_d_d3f17b7daf3def50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3f17b7daf3def50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3f17b7daf3def50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3f17b7daf3def50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3f17b7daf3def50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3f17b7daf3def50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3f17b7daf3def50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3f17b7daf3def50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3f17b7daf3def50)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3f17b7daf3def50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3f17b7daf3def50)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3f17b7daf3def50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3f17b7daf3def50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3f17b7daf3def50)]
    fn native_d3f17b7daf3def50(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3f17b7daf3def50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3f17b7daf3def50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3F17B7DAF3DEF50,
        GROUP_NAME,
        "count_rust_ladybird_d_d_d_d3f17b7daf3def50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3f17b7daf3def50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3f17b7daf3def50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3f17b7daf3def50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3f17b7daf3def50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3f17b7daf3def50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3f17b7daf3def50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3f17b7daf3def50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3f17b7daf3def50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3f17b7daf3def50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3f17b7daf3def50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3f17b7daf3def50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3f17b7daf3def50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3f17b7daf3def50)]
    fn rust_d3f17b7daf3def50(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3f17b7daf3def50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3f17b7daf3def50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3F17B7DAF3DEF50,
        GROUP_NAME,
        "count_rust_ladybird_d_d_d_d3f17b7daf3def50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3f17b7daf3def50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3f17b7daf3def50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3f17b7daf3def50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3f17b7daf3def50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3f17b7daf3def50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3f17b7daf3def50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3f17b7daf3def50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3f17b7daf3def50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3f17b7daf3def50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3f17b7daf3def50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3f17b7daf3def50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3f17b7daf3def50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3f17b7daf3def50)]
    fn reference_d3f17b7daf3def50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3f17b7daf3def50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee42814d0621cd04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE42814D0621CD04,
        GROUP_NAME,
        "count_pcre_opx_d_d_d_ee42814d0621cd04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee42814d0621cd04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee42814d0621cd04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee42814d0621cd04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee42814d0621cd04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee42814d0621cd04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee42814d0621cd04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee42814d0621cd04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee42814d0621cd04)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee42814d0621cd04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee42814d0621cd04)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee42814d0621cd04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee42814d0621cd04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee42814d0621cd04)]
    fn native_ee42814d0621cd04(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee42814d0621cd04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee42814d0621cd04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE42814D0621CD04,
        GROUP_NAME,
        "count_rust_opx_d_d_d_ee42814d0621cd04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee42814d0621cd04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee42814d0621cd04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee42814d0621cd04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee42814d0621cd04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee42814d0621cd04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee42814d0621cd04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee42814d0621cd04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee42814d0621cd04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee42814d0621cd04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee42814d0621cd04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee42814d0621cd04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee42814d0621cd04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee42814d0621cd04)]
    fn rust_ee42814d0621cd04(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee42814d0621cd04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee42814d0621cd04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE42814D0621CD04,
        GROUP_NAME,
        "count_rust_opx_d_d_d_ee42814d0621cd04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee42814d0621cd04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee42814d0621cd04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee42814d0621cd04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee42814d0621cd04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee42814d0621cd04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee42814d0621cd04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee42814d0621cd04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee42814d0621cd04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee42814d0621cd04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee42814d0621cd04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee42814d0621cd04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee42814d0621cd04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee42814d0621cd04)]
    fn reference_ee42814d0621cd04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee42814d0621cd04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee584c06772b00b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE584C06772B00B2,
        GROUP_NAME,
        "count_pcre_palemoon_d_d_d_ee584c06772b00b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee584c06772b00b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee584c06772b00b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee584c06772b00b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee584c06772b00b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee584c06772b00b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee584c06772b00b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee584c06772b00b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee584c06772b00b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee584c06772b00b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee584c06772b00b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee584c06772b00b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee584c06772b00b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee584c06772b00b2)]
    fn native_ee584c06772b00b2(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee584c06772b00b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee584c06772b00b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE584C06772B00B2,
        GROUP_NAME,
        "count_rust_palemoon_d_d_d_ee584c06772b00b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee584c06772b00b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee584c06772b00b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee584c06772b00b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee584c06772b00b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee584c06772b00b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee584c06772b00b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee584c06772b00b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee584c06772b00b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee584c06772b00b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee584c06772b00b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee584c06772b00b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee584c06772b00b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee584c06772b00b2)]
    fn rust_ee584c06772b00b2(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee584c06772b00b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee584c06772b00b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE584C06772B00B2,
        GROUP_NAME,
        "count_rust_palemoon_d_d_d_ee584c06772b00b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee584c06772b00b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee584c06772b00b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee584c06772b00b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee584c06772b00b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee584c06772b00b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee584c06772b00b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee584c06772b00b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee584c06772b00b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee584c06772b00b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee584c06772b00b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee584c06772b00b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee584c06772b00b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee584c06772b00b2)]
    fn reference_ee584c06772b00b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee584c06772b00b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7cfc3b125a27ed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7CFC3B125A27ED0,
        GROUP_NAME,
        "count_pcre_opt_d_d_d_f7cfc3b125a27ed0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7cfc3b125a27ed0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7cfc3b125a27ed0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7cfc3b125a27ed0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7cfc3b125a27ed0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7cfc3b125a27ed0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7cfc3b125a27ed0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7cfc3b125a27ed0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7cfc3b125a27ed0)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7cfc3b125a27ed0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7cfc3b125a27ed0)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7cfc3b125a27ed0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7cfc3b125a27ed0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7cfc3b125a27ed0)]
    fn native_f7cfc3b125a27ed0(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7cfc3b125a27ed0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7cfc3b125a27ed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7CFC3B125A27ED0,
        GROUP_NAME,
        "count_rust_opt_d_d_d_f7cfc3b125a27ed0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7cfc3b125a27ed0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7cfc3b125a27ed0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7cfc3b125a27ed0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7cfc3b125a27ed0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7cfc3b125a27ed0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7cfc3b125a27ed0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7cfc3b125a27ed0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7cfc3b125a27ed0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7cfc3b125a27ed0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7cfc3b125a27ed0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7cfc3b125a27ed0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7cfc3b125a27ed0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7cfc3b125a27ed0)]
    fn rust_f7cfc3b125a27ed0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7cfc3b125a27ed0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7cfc3b125a27ed0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7CFC3B125A27ED0,
        GROUP_NAME,
        "count_rust_opt_d_d_d_f7cfc3b125a27ed0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7cfc3b125a27ed0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7cfc3b125a27ed0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7cfc3b125a27ed0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7cfc3b125a27ed0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7cfc3b125a27ed0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7cfc3b125a27ed0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7cfc3b125a27ed0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7cfc3b125a27ed0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7cfc3b125a27ed0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7cfc3b125a27ed0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7cfc3b125a27ed0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7cfc3b125a27ed0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7cfc3b125a27ed0)]
    fn reference_f7cfc3b125a27ed0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7cfc3b125a27ed0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fceef275443a2e9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FCEEF275443A2E9E,
        GROUP_NAME,
        "count_pcre_arcgisearth_d_d_d_fceef275443a2e9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fceef275443a2e9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fceef275443a2e9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fceef275443a2e9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fceef275443a2e9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fceef275443a2e9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fceef275443a2e9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fceef275443a2e9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fceef275443a2e9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_fceef275443a2e9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fceef275443a2e9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_fceef275443a2e9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fceef275443a2e9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fceef275443a2e9e)]
    fn native_fceef275443a2e9e(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fceef275443a2e9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fceef275443a2e9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCEEF275443A2E9E,
        GROUP_NAME,
        "count_rust_arcgisearth_d_d_d_fceef275443a2e9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fceef275443a2e9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fceef275443a2e9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fceef275443a2e9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fceef275443a2e9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fceef275443a2e9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fceef275443a2e9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fceef275443a2e9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fceef275443a2e9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fceef275443a2e9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fceef275443a2e9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fceef275443a2e9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fceef275443a2e9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fceef275443a2e9e)]
    fn rust_fceef275443a2e9e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fceef275443a2e9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fceef275443a2e9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCEEF275443A2E9E,
        GROUP_NAME,
        "count_rust_arcgisearth_d_d_d_fceef275443a2e9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fceef275443a2e9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fceef275443a2e9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fceef275443a2e9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fceef275443a2e9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fceef275443a2e9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fceef275443a2e9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fceef275443a2e9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fceef275443a2e9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fceef275443a2e9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fceef275443a2e9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fceef275443a2e9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fceef275443a2e9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fceef275443a2e9e)]
    fn reference_fceef275443a2e9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fceef275443a2e9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0a3ba5a5eee71a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0A3BA5A5EEE71A5,
        GROUP_NAME,
        "count_pcre_version_d_d_d_b0a3ba5a5eee71a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0a3ba5a5eee71a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0a3ba5a5eee71a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0a3ba5a5eee71a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0a3ba5a5eee71a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0a3ba5a5eee71a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0a3ba5a5eee71a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0a3ba5a5eee71a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0a3ba5a5eee71a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0a3ba5a5eee71a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0a3ba5a5eee71a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0a3ba5a5eee71a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0a3ba5a5eee71a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0a3ba5a5eee71a5)]
    fn native_b0a3ba5a5eee71a5(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0a3ba5a5eee71a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0a3ba5a5eee71a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0A3BA5A5EEE71A5,
        GROUP_NAME,
        "count_rust_version_d_d_d_b0a3ba5a5eee71a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0a3ba5a5eee71a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0a3ba5a5eee71a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0a3ba5a5eee71a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0a3ba5a5eee71a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0a3ba5a5eee71a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0a3ba5a5eee71a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0a3ba5a5eee71a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0a3ba5a5eee71a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0a3ba5a5eee71a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0a3ba5a5eee71a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0a3ba5a5eee71a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0a3ba5a5eee71a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0a3ba5a5eee71a5)]
    fn rust_b0a3ba5a5eee71a5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0a3ba5a5eee71a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0a3ba5a5eee71a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0A3BA5A5EEE71A5,
        GROUP_NAME,
        "count_rust_version_d_d_d_b0a3ba5a5eee71a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0a3ba5a5eee71a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0a3ba5a5eee71a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0a3ba5a5eee71a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0a3ba5a5eee71a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0a3ba5a5eee71a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0a3ba5a5eee71a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0a3ba5a5eee71a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0a3ba5a5eee71a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0a3ba5a5eee71a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0a3ba5a5eee71a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0a3ba5a5eee71a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0a3ba5a5eee71a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0a3ba5a5eee71a5)]
    fn reference_b0a3ba5a5eee71a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0a3ba5a5eee71a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c0c2b04d74275f6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C0C2B04D74275F6C,
        GROUP_NAME,
        "count_pcre_espn_radio_d_d_c0c2b04d74275f6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c0c2b04d74275f6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c0c2b04d74275f6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c0c2b04d74275f6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c0c2b04d74275f6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c0c2b04d74275f6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c0c2b04d74275f6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c0c2b04d74275f6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c0c2b04d74275f6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_c0c2b04d74275f6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c0c2b04d74275f6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_c0c2b04d74275f6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c0c2b04d74275f6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c0c2b04d74275f6c)]
    fn native_c0c2b04d74275f6c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c0c2b04d74275f6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0c2b04d74275f6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0C2B04D74275F6C,
        GROUP_NAME,
        "count_rust_espn_radio_d_d_c0c2b04d74275f6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0c2b04d74275f6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0c2b04d74275f6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0c2b04d74275f6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0c2b04d74275f6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0c2b04d74275f6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0c2b04d74275f6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0c2b04d74275f6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0c2b04d74275f6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0c2b04d74275f6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0c2b04d74275f6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0c2b04d74275f6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0c2b04d74275f6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0c2b04d74275f6c)]
    fn rust_c0c2b04d74275f6c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0c2b04d74275f6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0c2b04d74275f6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0C2B04D74275F6C,
        GROUP_NAME,
        "count_rust_espn_radio_d_d_c0c2b04d74275f6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0c2b04d74275f6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0c2b04d74275f6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0c2b04d74275f6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0c2b04d74275f6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0c2b04d74275f6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0c2b04d74275f6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0c2b04d74275f6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0c2b04d74275f6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0c2b04d74275f6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0c2b04d74275f6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0c2b04d74275f6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0c2b04d74275f6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0c2b04d74275f6c)]
    fn reference_c0c2b04d74275f6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0c2b04d74275f6c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b006cfe7b33ec90b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B006CFE7B33EC90B,
        GROUP_NAME,
        "count_pcre_rekonq_d_d_d_b006cfe7b33ec90b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b006cfe7b33ec90b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b006cfe7b33ec90b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b006cfe7b33ec90b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b006cfe7b33ec90b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b006cfe7b33ec90b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b006cfe7b33ec90b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b006cfe7b33ec90b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b006cfe7b33ec90b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b006cfe7b33ec90b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b006cfe7b33ec90b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b006cfe7b33ec90b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b006cfe7b33ec90b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b006cfe7b33ec90b)]
    fn native_b006cfe7b33ec90b(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b006cfe7b33ec90b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b006cfe7b33ec90b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B006CFE7B33EC90B,
        GROUP_NAME,
        "count_rust_rekonq_d_d_d_b006cfe7b33ec90b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b006cfe7b33ec90b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b006cfe7b33ec90b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b006cfe7b33ec90b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b006cfe7b33ec90b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b006cfe7b33ec90b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b006cfe7b33ec90b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b006cfe7b33ec90b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b006cfe7b33ec90b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b006cfe7b33ec90b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b006cfe7b33ec90b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b006cfe7b33ec90b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b006cfe7b33ec90b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b006cfe7b33ec90b)]
    fn rust_b006cfe7b33ec90b(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b006cfe7b33ec90b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b006cfe7b33ec90b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B006CFE7B33EC90B,
        GROUP_NAME,
        "count_rust_rekonq_d_d_d_b006cfe7b33ec90b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b006cfe7b33ec90b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b006cfe7b33ec90b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b006cfe7b33ec90b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b006cfe7b33ec90b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b006cfe7b33ec90b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b006cfe7b33ec90b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b006cfe7b33ec90b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b006cfe7b33ec90b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b006cfe7b33ec90b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b006cfe7b33ec90b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b006cfe7b33ec90b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b006cfe7b33ec90b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b006cfe7b33ec90b)]
    fn reference_b006cfe7b33ec90b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b006cfe7b33ec90b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_436aa9f168c59871(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_436AA9F168C59871,
        GROUP_NAME,
        "count_pcre_amarok_d_d_d_436aa9f168c59871"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_436aa9f168c59871)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_436aa9f168c59871)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_436aa9f168c59871)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_436aa9f168c59871)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_436aa9f168c59871)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_436aa9f168c59871)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_436aa9f168c59871)]
    #[bench::zero_run(args = (7usize), setup = setup_native_436aa9f168c59871)]
    #[bench::space_run(args = (8usize), setup = setup_native_436aa9f168c59871)]
    #[bench::newline_run(args = (9usize), setup = setup_native_436aa9f168c59871)]
    #[bench::alternating(args = (10usize), setup = setup_native_436aa9f168c59871)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_436aa9f168c59871)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_436aa9f168c59871)]
    fn native_436aa9f168c59871(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_436aa9f168c59871"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_436aa9f168c59871(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_436AA9F168C59871,
        GROUP_NAME,
        "count_rust_amarok_d_d_d_436aa9f168c59871"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_436aa9f168c59871)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_436aa9f168c59871)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_436aa9f168c59871)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_436aa9f168c59871)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_436aa9f168c59871)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_436aa9f168c59871)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_436aa9f168c59871)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_436aa9f168c59871)]
    #[bench::space_run(args = (8usize), setup = setup_rust_436aa9f168c59871)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_436aa9f168c59871)]
    #[bench::alternating(args = (10usize), setup = setup_rust_436aa9f168c59871)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_436aa9f168c59871)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_436aa9f168c59871)]
    fn rust_436aa9f168c59871(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_436aa9f168c59871"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_436aa9f168c59871(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_436AA9F168C59871,
        GROUP_NAME,
        "count_rust_amarok_d_d_d_436aa9f168c59871"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_436aa9f168c59871)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_436aa9f168c59871)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_436aa9f168c59871)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_436aa9f168c59871)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_436aa9f168c59871)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_436aa9f168c59871)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_436aa9f168c59871)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_436aa9f168c59871)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_436aa9f168c59871)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_436aa9f168c59871)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_436aa9f168c59871)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_436aa9f168c59871)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_436aa9f168c59871)]
    fn reference_436aa9f168c59871(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_436aa9f168c59871"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0009621aefc2f22c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0009621AEFC2F22C,
        GROUP_NAME,
        "count_pcre_applewebkit_d_d_0_0009621aefc2f22c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0009621aefc2f22c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0009621aefc2f22c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0009621aefc2f22c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0009621aefc2f22c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0009621aefc2f22c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0009621aefc2f22c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0009621aefc2f22c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0009621aefc2f22c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0009621aefc2f22c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0009621aefc2f22c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0009621aefc2f22c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0009621aefc2f22c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0009621aefc2f22c)]
    fn native_0009621aefc2f22c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0009621aefc2f22c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0009621aefc2f22c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0009621AEFC2F22C,
        GROUP_NAME,
        "count_rust_applewebkit_d_d_0_0009621aefc2f22c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0009621aefc2f22c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0009621aefc2f22c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0009621aefc2f22c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0009621aefc2f22c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0009621aefc2f22c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0009621aefc2f22c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0009621aefc2f22c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0009621aefc2f22c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0009621aefc2f22c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0009621aefc2f22c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0009621aefc2f22c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0009621aefc2f22c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0009621aefc2f22c)]
    fn rust_0009621aefc2f22c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0009621aefc2f22c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0009621aefc2f22c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0009621AEFC2F22C,
        GROUP_NAME,
        "count_rust_applewebkit_d_d_0_0009621aefc2f22c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0009621aefc2f22c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0009621aefc2f22c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0009621aefc2f22c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0009621aefc2f22c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0009621aefc2f22c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0009621aefc2f22c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0009621aefc2f22c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0009621aefc2f22c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0009621aefc2f22c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0009621aefc2f22c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0009621aefc2f22c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0009621aefc2f22c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0009621aefc2f22c)]
    fn reference_0009621aefc2f22c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0009621aefc2f22c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c3fd371eb90c410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C3FD371EB90C410,
        GROUP_NAME,
        "count_pcre_mullvadbrowser_d_d_d_2c3fd371eb90c410"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c3fd371eb90c410)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c3fd371eb90c410)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c3fd371eb90c410)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c3fd371eb90c410)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c3fd371eb90c410)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c3fd371eb90c410)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c3fd371eb90c410)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c3fd371eb90c410)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c3fd371eb90c410)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c3fd371eb90c410)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c3fd371eb90c410)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c3fd371eb90c410)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c3fd371eb90c410)]
    fn native_2c3fd371eb90c410(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c3fd371eb90c410"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c3fd371eb90c410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C3FD371EB90C410,
        GROUP_NAME,
        "count_rust_mullvadbrowser_d_d_d_2c3fd371eb90c410"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c3fd371eb90c410)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c3fd371eb90c410)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c3fd371eb90c410)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c3fd371eb90c410)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c3fd371eb90c410)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c3fd371eb90c410)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c3fd371eb90c410)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c3fd371eb90c410)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c3fd371eb90c410)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c3fd371eb90c410)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c3fd371eb90c410)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c3fd371eb90c410)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c3fd371eb90c410)]
    fn rust_2c3fd371eb90c410(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c3fd371eb90c410"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c3fd371eb90c410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C3FD371EB90C410,
        GROUP_NAME,
        "count_rust_mullvadbrowser_d_d_d_2c3fd371eb90c410"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c3fd371eb90c410)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c3fd371eb90c410)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c3fd371eb90c410)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c3fd371eb90c410)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c3fd371eb90c410)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c3fd371eb90c410)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c3fd371eb90c410)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c3fd371eb90c410)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c3fd371eb90c410)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c3fd371eb90c410)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c3fd371eb90c410)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c3fd371eb90c410)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c3fd371eb90c410)]
    fn reference_2c3fd371eb90c410(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c3fd371eb90c410"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bdd499fdf1e2665d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDD499FDF1E2665D,
        GROUP_NAME,
        "count_pcre_instabridge_d_d_d_bdd499fdf1e2665d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bdd499fdf1e2665d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bdd499fdf1e2665d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bdd499fdf1e2665d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bdd499fdf1e2665d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bdd499fdf1e2665d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bdd499fdf1e2665d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bdd499fdf1e2665d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bdd499fdf1e2665d)]
    #[bench::space_run(args = (8usize), setup = setup_native_bdd499fdf1e2665d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bdd499fdf1e2665d)]
    #[bench::alternating(args = (10usize), setup = setup_native_bdd499fdf1e2665d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bdd499fdf1e2665d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bdd499fdf1e2665d)]
    fn native_bdd499fdf1e2665d(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bdd499fdf1e2665d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdd499fdf1e2665d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDD499FDF1E2665D,
        GROUP_NAME,
        "count_rust_instabridge_d_d_d_bdd499fdf1e2665d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdd499fdf1e2665d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdd499fdf1e2665d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdd499fdf1e2665d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdd499fdf1e2665d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdd499fdf1e2665d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdd499fdf1e2665d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdd499fdf1e2665d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdd499fdf1e2665d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdd499fdf1e2665d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdd499fdf1e2665d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdd499fdf1e2665d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdd499fdf1e2665d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdd499fdf1e2665d)]
    fn rust_bdd499fdf1e2665d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdd499fdf1e2665d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdd499fdf1e2665d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDD499FDF1E2665D,
        GROUP_NAME,
        "count_rust_instabridge_d_d_d_bdd499fdf1e2665d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdd499fdf1e2665d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdd499fdf1e2665d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdd499fdf1e2665d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdd499fdf1e2665d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdd499fdf1e2665d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdd499fdf1e2665d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdd499fdf1e2665d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdd499fdf1e2665d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdd499fdf1e2665d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdd499fdf1e2665d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdd499fdf1e2665d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdd499fdf1e2665d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdd499fdf1e2665d)]
    fn reference_bdd499fdf1e2665d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdd499fdf1e2665d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc0ac9c3666c2bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC0AC9C3666C2BEA,
        GROUP_NAME,
        "count_pcre_vivaldi_d_d_d_cc0ac9c3666c2bea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc0ac9c3666c2bea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc0ac9c3666c2bea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc0ac9c3666c2bea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc0ac9c3666c2bea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc0ac9c3666c2bea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc0ac9c3666c2bea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc0ac9c3666c2bea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc0ac9c3666c2bea)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc0ac9c3666c2bea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc0ac9c3666c2bea)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc0ac9c3666c2bea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc0ac9c3666c2bea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc0ac9c3666c2bea)]
    fn native_cc0ac9c3666c2bea(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc0ac9c3666c2bea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc0ac9c3666c2bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC0AC9C3666C2BEA,
        GROUP_NAME,
        "count_rust_vivaldi_d_d_d_cc0ac9c3666c2bea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc0ac9c3666c2bea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc0ac9c3666c2bea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc0ac9c3666c2bea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc0ac9c3666c2bea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc0ac9c3666c2bea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc0ac9c3666c2bea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc0ac9c3666c2bea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc0ac9c3666c2bea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc0ac9c3666c2bea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc0ac9c3666c2bea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc0ac9c3666c2bea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc0ac9c3666c2bea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc0ac9c3666c2bea)]
    fn rust_cc0ac9c3666c2bea(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc0ac9c3666c2bea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc0ac9c3666c2bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC0AC9C3666C2BEA,
        GROUP_NAME,
        "count_rust_vivaldi_d_d_d_cc0ac9c3666c2bea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc0ac9c3666c2bea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc0ac9c3666c2bea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc0ac9c3666c2bea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc0ac9c3666c2bea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc0ac9c3666c2bea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc0ac9c3666c2bea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc0ac9c3666c2bea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc0ac9c3666c2bea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc0ac9c3666c2bea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc0ac9c3666c2bea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc0ac9c3666c2bea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc0ac9c3666c2bea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc0ac9c3666c2bea)]
    fn reference_cc0ac9c3666c2bea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc0ac9c3666c2bea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d179309f25d0981b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D179309F25D0981B,
        GROUP_NAME,
        "count_pcre_espial_d_d_d_d179309f25d0981b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d179309f25d0981b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d179309f25d0981b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d179309f25d0981b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d179309f25d0981b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d179309f25d0981b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d179309f25d0981b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d179309f25d0981b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d179309f25d0981b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d179309f25d0981b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d179309f25d0981b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d179309f25d0981b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d179309f25d0981b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d179309f25d0981b)]
    fn native_d179309f25d0981b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d179309f25d0981b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d179309f25d0981b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D179309F25D0981B,
        GROUP_NAME,
        "count_rust_espial_d_d_d_d179309f25d0981b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d179309f25d0981b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d179309f25d0981b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d179309f25d0981b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d179309f25d0981b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d179309f25d0981b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d179309f25d0981b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d179309f25d0981b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d179309f25d0981b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d179309f25d0981b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d179309f25d0981b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d179309f25d0981b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d179309f25d0981b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d179309f25d0981b)]
    fn rust_d179309f25d0981b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d179309f25d0981b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d179309f25d0981b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D179309F25D0981B,
        GROUP_NAME,
        "count_rust_espial_d_d_d_d179309f25d0981b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d179309f25d0981b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d179309f25d0981b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d179309f25d0981b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d179309f25d0981b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d179309f25d0981b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d179309f25d0981b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d179309f25d0981b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d179309f25d0981b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d179309f25d0981b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d179309f25d0981b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d179309f25d0981b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d179309f25d0981b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d179309f25d0981b)]
    fn reference_d179309f25d0981b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d179309f25d0981b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fe89008004b636b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FE89008004B636B,
        GROUP_NAME,
        "count_pcre_ecosia_android_d_d_3fe89008004b636b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fe89008004b636b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fe89008004b636b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fe89008004b636b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fe89008004b636b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fe89008004b636b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fe89008004b636b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fe89008004b636b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fe89008004b636b)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fe89008004b636b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fe89008004b636b)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fe89008004b636b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fe89008004b636b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fe89008004b636b)]
    fn native_3fe89008004b636b(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fe89008004b636b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fe89008004b636b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FE89008004B636B,
        GROUP_NAME,
        "count_rust_ecosia_android_d_d_3fe89008004b636b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fe89008004b636b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fe89008004b636b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fe89008004b636b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fe89008004b636b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fe89008004b636b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fe89008004b636b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fe89008004b636b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fe89008004b636b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fe89008004b636b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fe89008004b636b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fe89008004b636b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fe89008004b636b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fe89008004b636b)]
    fn rust_3fe89008004b636b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fe89008004b636b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fe89008004b636b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FE89008004B636B,
        GROUP_NAME,
        "count_rust_ecosia_android_d_d_3fe89008004b636b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fe89008004b636b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fe89008004b636b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fe89008004b636b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fe89008004b636b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fe89008004b636b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fe89008004b636b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fe89008004b636b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fe89008004b636b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fe89008004b636b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fe89008004b636b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fe89008004b636b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fe89008004b636b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fe89008004b636b)]
    fn reference_3fe89008004b636b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fe89008004b636b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ab9ddabcc18e78b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AB9DDABCC18E78B,
        GROUP_NAME,
        "count_pcre_crios_d_d_d_4ab9ddabcc18e78b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ab9ddabcc18e78b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ab9ddabcc18e78b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ab9ddabcc18e78b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ab9ddabcc18e78b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ab9ddabcc18e78b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ab9ddabcc18e78b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ab9ddabcc18e78b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ab9ddabcc18e78b)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ab9ddabcc18e78b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ab9ddabcc18e78b)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ab9ddabcc18e78b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ab9ddabcc18e78b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ab9ddabcc18e78b)]
    fn native_4ab9ddabcc18e78b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ab9ddabcc18e78b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ab9ddabcc18e78b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4AB9DDABCC18E78B,
        GROUP_NAME,
        "count_rust_crios_d_d_d_4ab9ddabcc18e78b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ab9ddabcc18e78b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ab9ddabcc18e78b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ab9ddabcc18e78b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ab9ddabcc18e78b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ab9ddabcc18e78b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ab9ddabcc18e78b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ab9ddabcc18e78b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ab9ddabcc18e78b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ab9ddabcc18e78b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ab9ddabcc18e78b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ab9ddabcc18e78b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ab9ddabcc18e78b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ab9ddabcc18e78b)]
    fn rust_4ab9ddabcc18e78b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ab9ddabcc18e78b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ab9ddabcc18e78b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AB9DDABCC18E78B,
        GROUP_NAME,
        "count_rust_crios_d_d_d_4ab9ddabcc18e78b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ab9ddabcc18e78b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ab9ddabcc18e78b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ab9ddabcc18e78b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ab9ddabcc18e78b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ab9ddabcc18e78b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ab9ddabcc18e78b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ab9ddabcc18e78b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ab9ddabcc18e78b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ab9ddabcc18e78b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ab9ddabcc18e78b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ab9ddabcc18e78b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ab9ddabcc18e78b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ab9ddabcc18e78b)]
    fn reference_4ab9ddabcc18e78b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ab9ddabcc18e78b"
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
                criterion::BenchmarkId::new(NATIVE_E4CFB16D5D0B40CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4cfb16d5d0b40cb(regime);
                    bencher.iter(|| native_e4cfb16d5d0b40cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4CFB16D5D0B40CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4cfb16d5d0b40cb(regime);
                    bencher.iter(|| rust_e4cfb16d5d0b40cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4CFB16D5D0B40CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4cfb16d5d0b40cb(regime);
                    bencher.iter(|| reference_e4cfb16d5d0b40cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_879806FE253F8F47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_879806fe253f8f47(regime);
                    bencher.iter(|| native_879806fe253f8f47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_879806FE253F8F47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_879806fe253f8f47(regime);
                    bencher.iter(|| rust_879806fe253f8f47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_879806FE253F8F47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_879806fe253f8f47(regime);
                    bencher.iter(|| reference_879806fe253f8f47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5CD06F483A945C13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5cd06f483a945c13(regime);
                    bencher.iter(|| native_5cd06f483a945c13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CD06F483A945C13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cd06f483a945c13(regime);
                    bencher.iter(|| rust_5cd06f483a945c13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CD06F483A945C13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cd06f483a945c13(regime);
                    bencher.iter(|| reference_5cd06f483a945c13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E923FC73FF84509D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e923fc73ff84509d(regime);
                    bencher.iter(|| native_e923fc73ff84509d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E923FC73FF84509D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e923fc73ff84509d(regime);
                    bencher.iter(|| rust_e923fc73ff84509d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E923FC73FF84509D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e923fc73ff84509d(regime);
                    bencher.iter(|| reference_e923fc73ff84509d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0958AE8266C94AA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0958ae8266c94aa4(regime);
                    bencher.iter(|| native_0958ae8266c94aa4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0958AE8266C94AA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0958ae8266c94aa4(regime);
                    bencher.iter(|| rust_0958ae8266c94aa4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0958AE8266C94AA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0958ae8266c94aa4(regime);
                    bencher.iter(|| reference_0958ae8266c94aa4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_322AE90291598F18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_322ae90291598f18(regime);
                    bencher.iter(|| native_322ae90291598f18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_322AE90291598F18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_322ae90291598f18(regime);
                    bencher.iter(|| rust_322ae90291598f18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_322AE90291598F18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_322ae90291598f18(regime);
                    bencher.iter(|| reference_322ae90291598f18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3BD34DEAEA69AE5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3bd34deaea69ae5e(regime);
                    bencher.iter(|| native_3bd34deaea69ae5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BD34DEAEA69AE5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3bd34deaea69ae5e(regime);
                    bencher.iter(|| rust_3bd34deaea69ae5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BD34DEAEA69AE5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3bd34deaea69ae5e(regime);
                    bencher.iter(|| reference_3bd34deaea69ae5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AB2348AEBDFF327.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ab2348aebdff327(regime);
                    bencher.iter(|| native_5ab2348aebdff327(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AB2348AEBDFF327.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ab2348aebdff327(regime);
                    bencher.iter(|| rust_5ab2348aebdff327(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AB2348AEBDFF327.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ab2348aebdff327(regime);
                    bencher.iter(|| reference_5ab2348aebdff327(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AC818A75B605218.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ac818a75b605218(regime);
                    bencher.iter(|| native_5ac818a75b605218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AC818A75B605218.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ac818a75b605218(regime);
                    bencher.iter(|| rust_5ac818a75b605218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AC818A75B605218.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ac818a75b605218(regime);
                    bencher.iter(|| reference_5ac818a75b605218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75EB0EA662D925FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75eb0ea662d925fb(regime);
                    bencher.iter(|| native_75eb0ea662d925fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75EB0EA662D925FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75eb0ea662d925fb(regime);
                    bencher.iter(|| rust_75eb0ea662d925fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75EB0EA662D925FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75eb0ea662d925fb(regime);
                    bencher.iter(|| reference_75eb0ea662d925fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B554DF7C7E93A7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b554df7c7e93a7c(regime);
                    bencher.iter(|| native_7b554df7c7e93a7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B554DF7C7E93A7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b554df7c7e93a7c(regime);
                    bencher.iter(|| rust_7b554df7c7e93a7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B554DF7C7E93A7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b554df7c7e93a7c(regime);
                    bencher.iter(|| reference_7b554df7c7e93a7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A999AB9D8FD0781.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a999ab9d8fd0781(regime);
                    bencher.iter(|| native_8a999ab9d8fd0781(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A999AB9D8FD0781.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a999ab9d8fd0781(regime);
                    bencher.iter(|| rust_8a999ab9d8fd0781(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A999AB9D8FD0781.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a999ab9d8fd0781(regime);
                    bencher.iter(|| reference_8a999ab9d8fd0781(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B915602BC80C70B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b915602bc80c70b(regime);
                    bencher.iter(|| native_9b915602bc80c70b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B915602BC80C70B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b915602bc80c70b(regime);
                    bencher.iter(|| rust_9b915602bc80c70b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B915602BC80C70B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b915602bc80c70b(regime);
                    bencher.iter(|| reference_9b915602bc80c70b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A30BF096D8BA62B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a30bf096d8ba62b4(regime);
                    bencher.iter(|| native_a30bf096d8ba62b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A30BF096D8BA62B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a30bf096d8ba62b4(regime);
                    bencher.iter(|| rust_a30bf096d8ba62b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A30BF096D8BA62B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a30bf096d8ba62b4(regime);
                    bencher.iter(|| reference_a30bf096d8ba62b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFEFE681EF7B7502.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afefe681ef7b7502(regime);
                    bencher.iter(|| native_afefe681ef7b7502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFEFE681EF7B7502.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afefe681ef7b7502(regime);
                    bencher.iter(|| rust_afefe681ef7b7502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFEFE681EF7B7502.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afefe681ef7b7502(regime);
                    bencher.iter(|| reference_afefe681ef7b7502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D1CA0BEAAB227E35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d1ca0beaab227e35(regime);
                    bencher.iter(|| native_d1ca0beaab227e35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1CA0BEAAB227E35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1ca0beaab227e35(regime);
                    bencher.iter(|| rust_d1ca0beaab227e35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1CA0BEAAB227E35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1ca0beaab227e35(regime);
                    bencher.iter(|| reference_d1ca0beaab227e35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3F17B7DAF3DEF50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3f17b7daf3def50(regime);
                    bencher.iter(|| native_d3f17b7daf3def50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3F17B7DAF3DEF50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3f17b7daf3def50(regime);
                    bencher.iter(|| rust_d3f17b7daf3def50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3F17B7DAF3DEF50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3f17b7daf3def50(regime);
                    bencher.iter(|| reference_d3f17b7daf3def50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE42814D0621CD04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee42814d0621cd04(regime);
                    bencher.iter(|| native_ee42814d0621cd04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE42814D0621CD04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee42814d0621cd04(regime);
                    bencher.iter(|| rust_ee42814d0621cd04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE42814D0621CD04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee42814d0621cd04(regime);
                    bencher.iter(|| reference_ee42814d0621cd04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE584C06772B00B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee584c06772b00b2(regime);
                    bencher.iter(|| native_ee584c06772b00b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE584C06772B00B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee584c06772b00b2(regime);
                    bencher.iter(|| rust_ee584c06772b00b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE584C06772B00B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee584c06772b00b2(regime);
                    bencher.iter(|| reference_ee584c06772b00b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7CFC3B125A27ED0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7cfc3b125a27ed0(regime);
                    bencher.iter(|| native_f7cfc3b125a27ed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7CFC3B125A27ED0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7cfc3b125a27ed0(regime);
                    bencher.iter(|| rust_f7cfc3b125a27ed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7CFC3B125A27ED0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7cfc3b125a27ed0(regime);
                    bencher.iter(|| reference_f7cfc3b125a27ed0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FCEEF275443A2E9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fceef275443a2e9e(regime);
                    bencher.iter(|| native_fceef275443a2e9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCEEF275443A2E9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fceef275443a2e9e(regime);
                    bencher.iter(|| rust_fceef275443a2e9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCEEF275443A2E9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fceef275443a2e9e(regime);
                    bencher.iter(|| reference_fceef275443a2e9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0A3BA5A5EEE71A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0a3ba5a5eee71a5(regime);
                    bencher.iter(|| native_b0a3ba5a5eee71a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0A3BA5A5EEE71A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0a3ba5a5eee71a5(regime);
                    bencher.iter(|| rust_b0a3ba5a5eee71a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0A3BA5A5EEE71A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0a3ba5a5eee71a5(regime);
                    bencher.iter(|| reference_b0a3ba5a5eee71a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C0C2B04D74275F6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c0c2b04d74275f6c(regime);
                    bencher.iter(|| native_c0c2b04d74275f6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0C2B04D74275F6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0c2b04d74275f6c(regime);
                    bencher.iter(|| rust_c0c2b04d74275f6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0C2B04D74275F6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0c2b04d74275f6c(regime);
                    bencher.iter(|| reference_c0c2b04d74275f6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B006CFE7B33EC90B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b006cfe7b33ec90b(regime);
                    bencher.iter(|| native_b006cfe7b33ec90b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B006CFE7B33EC90B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b006cfe7b33ec90b(regime);
                    bencher.iter(|| rust_b006cfe7b33ec90b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B006CFE7B33EC90B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b006cfe7b33ec90b(regime);
                    bencher.iter(|| reference_b006cfe7b33ec90b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_436AA9F168C59871.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_436aa9f168c59871(regime);
                    bencher.iter(|| native_436aa9f168c59871(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_436AA9F168C59871.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_436aa9f168c59871(regime);
                    bencher.iter(|| rust_436aa9f168c59871(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_436AA9F168C59871.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_436aa9f168c59871(regime);
                    bencher.iter(|| reference_436aa9f168c59871(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0009621AEFC2F22C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0009621aefc2f22c(regime);
                    bencher.iter(|| native_0009621aefc2f22c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0009621AEFC2F22C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0009621aefc2f22c(regime);
                    bencher.iter(|| rust_0009621aefc2f22c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0009621AEFC2F22C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0009621aefc2f22c(regime);
                    bencher.iter(|| reference_0009621aefc2f22c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C3FD371EB90C410.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c3fd371eb90c410(regime);
                    bencher.iter(|| native_2c3fd371eb90c410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C3FD371EB90C410.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c3fd371eb90c410(regime);
                    bencher.iter(|| rust_2c3fd371eb90c410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C3FD371EB90C410.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c3fd371eb90c410(regime);
                    bencher.iter(|| reference_2c3fd371eb90c410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDD499FDF1E2665D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bdd499fdf1e2665d(regime);
                    bencher.iter(|| native_bdd499fdf1e2665d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDD499FDF1E2665D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdd499fdf1e2665d(regime);
                    bencher.iter(|| rust_bdd499fdf1e2665d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDD499FDF1E2665D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdd499fdf1e2665d(regime);
                    bencher.iter(|| reference_bdd499fdf1e2665d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC0AC9C3666C2BEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc0ac9c3666c2bea(regime);
                    bencher.iter(|| native_cc0ac9c3666c2bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC0AC9C3666C2BEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc0ac9c3666c2bea(regime);
                    bencher.iter(|| rust_cc0ac9c3666c2bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC0AC9C3666C2BEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc0ac9c3666c2bea(regime);
                    bencher.iter(|| reference_cc0ac9c3666c2bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D179309F25D0981B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d179309f25d0981b(regime);
                    bencher.iter(|| native_d179309f25d0981b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D179309F25D0981B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d179309f25d0981b(regime);
                    bencher.iter(|| rust_d179309f25d0981b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D179309F25D0981B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d179309f25d0981b(regime);
                    bencher.iter(|| reference_d179309f25d0981b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FE89008004B636B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fe89008004b636b(regime);
                    bencher.iter(|| native_3fe89008004b636b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FE89008004B636B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fe89008004b636b(regime);
                    bencher.iter(|| rust_3fe89008004b636b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FE89008004B636B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fe89008004b636b(regime);
                    bencher.iter(|| reference_3fe89008004b636b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AB9DDABCC18E78B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ab9ddabcc18e78b(regime);
                    bencher.iter(|| native_4ab9ddabcc18e78b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AB9DDABCC18E78B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ab9ddabcc18e78b(regime);
                    bencher.iter(|| rust_4ab9ddabcc18e78b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AB9DDABCC18E78B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ab9ddabcc18e78b(regime);
                    bencher.iter(|| reference_4ab9ddabcc18e78b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E4CFB16D5D0B40CB , RUST_E4CFB16D5D0B40CB , REFERENCE_E4CFB16D5D0B40CB , NATIVE_879806FE253F8F47 , RUST_879806FE253F8F47 , REFERENCE_879806FE253F8F47 , NATIVE_5CD06F483A945C13 , RUST_5CD06F483A945C13 , REFERENCE_5CD06F483A945C13 , NATIVE_E923FC73FF84509D , RUST_E923FC73FF84509D , REFERENCE_E923FC73FF84509D , NATIVE_0958AE8266C94AA4 , RUST_0958AE8266C94AA4 , REFERENCE_0958AE8266C94AA4 , NATIVE_322AE90291598F18 , RUST_322AE90291598F18 , REFERENCE_322AE90291598F18 , NATIVE_3BD34DEAEA69AE5E , RUST_3BD34DEAEA69AE5E , REFERENCE_3BD34DEAEA69AE5E , NATIVE_5AB2348AEBDFF327 , RUST_5AB2348AEBDFF327 , REFERENCE_5AB2348AEBDFF327 , NATIVE_5AC818A75B605218 , RUST_5AC818A75B605218 , REFERENCE_5AC818A75B605218 , NATIVE_75EB0EA662D925FB , RUST_75EB0EA662D925FB , REFERENCE_75EB0EA662D925FB , NATIVE_7B554DF7C7E93A7C , RUST_7B554DF7C7E93A7C , REFERENCE_7B554DF7C7E93A7C , NATIVE_8A999AB9D8FD0781 , RUST_8A999AB9D8FD0781 , REFERENCE_8A999AB9D8FD0781 , NATIVE_9B915602BC80C70B , RUST_9B915602BC80C70B , REFERENCE_9B915602BC80C70B , NATIVE_A30BF096D8BA62B4 , RUST_A30BF096D8BA62B4 , REFERENCE_A30BF096D8BA62B4 , NATIVE_AFEFE681EF7B7502 , RUST_AFEFE681EF7B7502 , REFERENCE_AFEFE681EF7B7502 , NATIVE_D1CA0BEAAB227E35 , RUST_D1CA0BEAAB227E35 , REFERENCE_D1CA0BEAAB227E35 , NATIVE_D3F17B7DAF3DEF50 , RUST_D3F17B7DAF3DEF50 , REFERENCE_D3F17B7DAF3DEF50 , NATIVE_EE42814D0621CD04 , RUST_EE42814D0621CD04 , REFERENCE_EE42814D0621CD04 , NATIVE_EE584C06772B00B2 , RUST_EE584C06772B00B2 , REFERENCE_EE584C06772B00B2 , NATIVE_F7CFC3B125A27ED0 , RUST_F7CFC3B125A27ED0 , REFERENCE_F7CFC3B125A27ED0 , NATIVE_FCEEF275443A2E9E , RUST_FCEEF275443A2E9E , REFERENCE_FCEEF275443A2E9E , NATIVE_B0A3BA5A5EEE71A5 , RUST_B0A3BA5A5EEE71A5 , REFERENCE_B0A3BA5A5EEE71A5 , NATIVE_C0C2B04D74275F6C , RUST_C0C2B04D74275F6C , REFERENCE_C0C2B04D74275F6C , NATIVE_B006CFE7B33EC90B , RUST_B006CFE7B33EC90B , REFERENCE_B006CFE7B33EC90B , NATIVE_436AA9F168C59871 , RUST_436AA9F168C59871 , REFERENCE_436AA9F168C59871 , NATIVE_0009621AEFC2F22C , RUST_0009621AEFC2F22C , REFERENCE_0009621AEFC2F22C , NATIVE_2C3FD371EB90C410 , RUST_2C3FD371EB90C410 , REFERENCE_2C3FD371EB90C410 , NATIVE_BDD499FDF1E2665D , RUST_BDD499FDF1E2665D , REFERENCE_BDD499FDF1E2665D , NATIVE_CC0AC9C3666C2BEA , RUST_CC0AC9C3666C2BEA , REFERENCE_CC0AC9C3666C2BEA , NATIVE_D179309F25D0981B , RUST_D179309F25D0981B , REFERENCE_D179309F25D0981B , NATIVE_3FE89008004B636B , RUST_3FE89008004B636B , REFERENCE_3FE89008004B636B , NATIVE_4AB9DDABCC18E78B , RUST_4AB9DDABCC18E78B , REFERENCE_4AB9DDABCC18E78B] , } , } ,);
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
