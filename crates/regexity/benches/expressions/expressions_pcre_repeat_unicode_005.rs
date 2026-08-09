//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_005";
regexity::regex!(
    Native0,
    "(Camoufox) Camoufox (\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(Camoufox) Camoufox (\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(Lite Browser)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(Lite Browser)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(ELinks) \\((\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(ELinks) \\((\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(facebookexternalhit)/(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(facebookexternalhit)/(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(JOSM)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(JOSM)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(ELinks)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(ELinks)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(SEMC\\-Browser)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(SEMC\\-Browser)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(Twitterbot)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(Twitterbot)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(Fancy) Cloud Music (\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(Fancy) Cloud Music (\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(NokiaBrowser)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(NokiaBrowser)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(RuxitSynthetic)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(RuxitSynthetic)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(Phantom)/V(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(Phantom)/V(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(Kindle)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(Kindle)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(RSS_Radio) (\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(RSS_Radio) (\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(SE 2\\.X) MetaSr (\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(SE 2\\.X) MetaSr (\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(PHX)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(PHX)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(Pre)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(Pre)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(Thano)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(Thano)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(python-requests)/(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(python-requests)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(Tableau)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(Tableau)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(SLP Browser)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(SLP Browser)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(Links) \\((\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(Links) \\((\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(Blazer)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(Blazer)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(NewRelicPinger)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(NewRelicPinger)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(Colt)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(Colt)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(QtWeb) Internet Browser/(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(QtWeb) Internet Browser/(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(Ladybird)\\/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(Ladybird)\\/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(OmniWeb)/v(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(OmniWeb)/v(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(Embider)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(Embider)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(MyIBrow)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(MyIBrow)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(Series60)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(Series60)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(CITA) RSS Aggregator/(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(CITA) RSS Aggregator/(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1884usize,
        id: "09158c6e915ccdd4",
        pattern: "(Camoufox) Camoufox (\\d+)\\.(\\d+)",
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
        index: 2016usize,
        id: "18ca582553e8b109",
        pattern: "(Lite Browser)/(\\d+)\\.(\\d+)",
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
        index: 1920usize,
        id: "1b0a869f019d0a34",
        pattern: "(ELinks) \\((\\d+)\\.(\\d+)",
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
        index: 3055usize,
        id: "1c897cb6044caa8b",
        pattern: "(facebookexternalhit)/(\\d+)\\.(\\d+)",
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
        index: 1993usize,
        id: "1fe954f7cd3bf4c6",
        pattern: "(JOSM)/(\\d+)\\.(\\d+)",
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
        index: 1921usize,
        id: "23502b7b8fef87c5",
        pattern: "(ELinks)/(\\d+)\\.(\\d+)",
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
        index: 2146usize,
        id: "2e0eb6be3d822f02",
        pattern: "(SEMC\\-Browser)/(\\d+)\\.(\\d+)",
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
        index: 2203usize,
        id: "3911cb3deb024581",
        pattern: "(Twitterbot)/(\\d+)\\.(\\d+)",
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
        index: 1940usize,
        id: "40276c31db456e45",
        pattern: "(Fancy) Cloud Music (\\d+)\\.(\\d+)",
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
        index: 2049usize,
        id: "4618b2aaf193836b",
        pattern: "(NokiaBrowser)/(\\d+)\\.(\\d+)",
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
        index: 2135usize,
        id: "47192fea0c3c08a4",
        pattern: "(RuxitSynthetic)/(\\d+)\\.(\\d+)",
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
        index: 2087usize,
        id: "4a5f6be063609818",
        pattern: "(Phantom)/V(\\d+)\\.(\\d+)",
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
        index: 2000usize,
        id: "4bcb39919aac2474",
        pattern: "(Kindle)/(\\d+)\\.(\\d+)",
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
        index: 2127usize,
        id: "584d865c220e65ea",
        pattern: "(RSS_Radio) (\\d+)\\.(\\d+)",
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
        index: 2145usize,
        id: "5b03adce6d15c926",
        pattern: "(SE 2\\.X) MetaSr (\\d+)\\.(\\d+)",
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
        index: 2082usize,
        id: "61a44f8c28c17833",
        pattern: "(PHX)/(\\d+)\\.(\\d+)",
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
        index: 2105usize,
        id: "640ed27bbba3960a",
        pattern: "(Pre)/(\\d+)\\.(\\d+)",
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
        index: 2185usize,
        id: "66cc1b9bae33706b",
        pattern: "(Thano)/(\\d+)\\.(\\d+)",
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
        index: 3174usize,
        id: "71aec6a592f7016c",
        pattern: "(python-requests)/(\\d+)\\.(\\d+)",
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
        index: 2179usize,
        id: "78f834d937324295",
        pattern: "(Tableau)/(\\d+)\\.(\\d+)",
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
        index: 2148usize,
        id: "7e7d78e56ae03572",
        pattern: "(SLP Browser)/(\\d+)\\.(\\d+)",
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
        index: 2012usize,
        id: "895c004d562e4ecf",
        pattern: "(Links) \\((\\d+)\\.(\\d+)",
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
        index: 1853usize,
        id: "8b5a93ec33069f1f",
        pattern: "(Blazer)/(\\d+)\\.(\\d+)",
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
        index: 2045usize,
        id: "8e6ccd270d0b3f3b",
        pattern: "(NewRelicPinger)/(\\d+)\\.(\\d+)",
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
        index: 1898usize,
        id: "93a16cf7a8465b2f",
        pattern: "(Colt)/(\\d+)\\.(\\d+)",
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
        index: 2115usize,
        id: "9822a9f85a038b63",
        pattern: "(QtWeb) Internet Browser/(\\d+)\\.(\\d+)",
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
        index: 2008usize,
        id: "98e8fd2333696734",
        pattern: "(Ladybird)\\/(\\d+)\\.(\\d+)",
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
        index: 2069usize,
        id: "a1f54b033e718be0",
        pattern: "(OmniWeb)/v(\\d+)\\.(\\d+)",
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
        index: 1929usize,
        id: "a2ed31a9c65972b1",
        pattern: "(Embider)/(\\d+)\\.(\\d+)",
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
        index: 2034usize,
        id: "a669ed44e54acca8",
        pattern: "(MyIBrow)/(\\d+)\\.(\\d+)",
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
        index: 2158usize,
        id: "a9a4d08e88e30342",
        pattern: "(Series60)/(\\d+)\\.(\\d+)",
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
        index: 1879usize,
        id: "b707f1c1a386cb33",
        pattern: "(CITA) RSS Aggregator/(\\d+)\\.(\\d+)",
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
    fn setup_native_09158c6e915ccdd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09158C6E915CCDD4,
        GROUP_NAME,
        "count_pcre_camoufox_camoufox_d_d_09158c6e915ccdd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09158c6e915ccdd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09158c6e915ccdd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09158c6e915ccdd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09158c6e915ccdd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09158c6e915ccdd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09158c6e915ccdd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09158c6e915ccdd4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09158c6e915ccdd4)]
    #[bench::space_run(args = (8usize), setup = setup_native_09158c6e915ccdd4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09158c6e915ccdd4)]
    #[bench::alternating(args = (10usize), setup = setup_native_09158c6e915ccdd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09158c6e915ccdd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09158c6e915ccdd4)]
    fn native_09158c6e915ccdd4(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09158c6e915ccdd4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09158c6e915ccdd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09158C6E915CCDD4,
        GROUP_NAME,
        "count_rust_camoufox_camoufox_d_d_09158c6e915ccdd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09158c6e915ccdd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09158c6e915ccdd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09158c6e915ccdd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09158c6e915ccdd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09158c6e915ccdd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09158c6e915ccdd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09158c6e915ccdd4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09158c6e915ccdd4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09158c6e915ccdd4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09158c6e915ccdd4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09158c6e915ccdd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09158c6e915ccdd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09158c6e915ccdd4)]
    fn rust_09158c6e915ccdd4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09158c6e915ccdd4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09158c6e915ccdd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09158C6E915CCDD4,
        GROUP_NAME,
        "count_rust_camoufox_camoufox_d_d_09158c6e915ccdd4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09158c6e915ccdd4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09158c6e915ccdd4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09158c6e915ccdd4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09158c6e915ccdd4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09158c6e915ccdd4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09158c6e915ccdd4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09158c6e915ccdd4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09158c6e915ccdd4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09158c6e915ccdd4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09158c6e915ccdd4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09158c6e915ccdd4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09158c6e915ccdd4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09158c6e915ccdd4)]
    fn reference_09158c6e915ccdd4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09158c6e915ccdd4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18ca582553e8b109(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18CA582553E8B109,
        GROUP_NAME,
        "count_pcre_lite_browser_d_d_18ca582553e8b109"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18ca582553e8b109)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18ca582553e8b109)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18ca582553e8b109)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18ca582553e8b109)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18ca582553e8b109)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18ca582553e8b109)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18ca582553e8b109)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18ca582553e8b109)]
    #[bench::space_run(args = (8usize), setup = setup_native_18ca582553e8b109)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18ca582553e8b109)]
    #[bench::alternating(args = (10usize), setup = setup_native_18ca582553e8b109)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18ca582553e8b109)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18ca582553e8b109)]
    fn native_18ca582553e8b109(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18ca582553e8b109"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18ca582553e8b109(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18CA582553E8B109,
        GROUP_NAME,
        "count_rust_lite_browser_d_d_18ca582553e8b109"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18ca582553e8b109)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18ca582553e8b109)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18ca582553e8b109)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18ca582553e8b109)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18ca582553e8b109)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18ca582553e8b109)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18ca582553e8b109)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18ca582553e8b109)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18ca582553e8b109)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18ca582553e8b109)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18ca582553e8b109)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18ca582553e8b109)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18ca582553e8b109)]
    fn rust_18ca582553e8b109(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18ca582553e8b109"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18ca582553e8b109(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18CA582553E8B109,
        GROUP_NAME,
        "count_rust_lite_browser_d_d_18ca582553e8b109"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18ca582553e8b109)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18ca582553e8b109)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18ca582553e8b109)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18ca582553e8b109)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18ca582553e8b109)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18ca582553e8b109)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18ca582553e8b109)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18ca582553e8b109)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18ca582553e8b109)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18ca582553e8b109)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18ca582553e8b109)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18ca582553e8b109)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18ca582553e8b109)]
    fn reference_18ca582553e8b109(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18ca582553e8b109"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b0a869f019d0a34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B0A869F019D0A34,
        GROUP_NAME,
        "count_pcre_elinks_d_d_1b0a869f019d0a34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b0a869f019d0a34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b0a869f019d0a34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b0a869f019d0a34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b0a869f019d0a34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b0a869f019d0a34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b0a869f019d0a34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b0a869f019d0a34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b0a869f019d0a34)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b0a869f019d0a34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b0a869f019d0a34)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b0a869f019d0a34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b0a869f019d0a34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b0a869f019d0a34)]
    fn native_1b0a869f019d0a34(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b0a869f019d0a34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b0a869f019d0a34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B0A869F019D0A34,
        GROUP_NAME,
        "count_rust_elinks_d_d_1b0a869f019d0a34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b0a869f019d0a34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b0a869f019d0a34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b0a869f019d0a34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b0a869f019d0a34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b0a869f019d0a34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b0a869f019d0a34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b0a869f019d0a34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b0a869f019d0a34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b0a869f019d0a34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b0a869f019d0a34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b0a869f019d0a34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b0a869f019d0a34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b0a869f019d0a34)]
    fn rust_1b0a869f019d0a34(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b0a869f019d0a34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b0a869f019d0a34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B0A869F019D0A34,
        GROUP_NAME,
        "count_rust_elinks_d_d_1b0a869f019d0a34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b0a869f019d0a34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b0a869f019d0a34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b0a869f019d0a34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b0a869f019d0a34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b0a869f019d0a34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b0a869f019d0a34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b0a869f019d0a34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b0a869f019d0a34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b0a869f019d0a34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b0a869f019d0a34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b0a869f019d0a34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b0a869f019d0a34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b0a869f019d0a34)]
    fn reference_1b0a869f019d0a34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b0a869f019d0a34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c897cb6044caa8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C897CB6044CAA8B,
        GROUP_NAME,
        "count_pcre_facebookexternalhit_d_d_1c897cb6044caa8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c897cb6044caa8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c897cb6044caa8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c897cb6044caa8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c897cb6044caa8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c897cb6044caa8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c897cb6044caa8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c897cb6044caa8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c897cb6044caa8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c897cb6044caa8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c897cb6044caa8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c897cb6044caa8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c897cb6044caa8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c897cb6044caa8b)]
    fn native_1c897cb6044caa8b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c897cb6044caa8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c897cb6044caa8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C897CB6044CAA8B,
        GROUP_NAME,
        "count_rust_facebookexternalhit_d_d_1c897cb6044caa8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c897cb6044caa8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c897cb6044caa8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c897cb6044caa8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c897cb6044caa8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c897cb6044caa8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c897cb6044caa8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c897cb6044caa8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c897cb6044caa8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c897cb6044caa8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c897cb6044caa8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c897cb6044caa8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c897cb6044caa8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c897cb6044caa8b)]
    fn rust_1c897cb6044caa8b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c897cb6044caa8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c897cb6044caa8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C897CB6044CAA8B,
        GROUP_NAME,
        "count_rust_facebookexternalhit_d_d_1c897cb6044caa8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c897cb6044caa8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c897cb6044caa8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c897cb6044caa8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c897cb6044caa8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c897cb6044caa8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c897cb6044caa8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c897cb6044caa8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c897cb6044caa8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c897cb6044caa8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c897cb6044caa8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c897cb6044caa8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c897cb6044caa8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c897cb6044caa8b)]
    fn reference_1c897cb6044caa8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c897cb6044caa8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1fe954f7cd3bf4c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1FE954F7CD3BF4C6,
        GROUP_NAME,
        "count_pcre_josm_d_d_1fe954f7cd3bf4c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1fe954f7cd3bf4c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1fe954f7cd3bf4c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1fe954f7cd3bf4c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1fe954f7cd3bf4c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1fe954f7cd3bf4c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1fe954f7cd3bf4c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1fe954f7cd3bf4c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1fe954f7cd3bf4c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_1fe954f7cd3bf4c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1fe954f7cd3bf4c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_1fe954f7cd3bf4c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1fe954f7cd3bf4c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1fe954f7cd3bf4c6)]
    fn native_1fe954f7cd3bf4c6(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1fe954f7cd3bf4c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fe954f7cd3bf4c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FE954F7CD3BF4C6,
        GROUP_NAME,
        "count_rust_josm_d_d_1fe954f7cd3bf4c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1fe954f7cd3bf4c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fe954f7cd3bf4c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fe954f7cd3bf4c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fe954f7cd3bf4c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fe954f7cd3bf4c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fe954f7cd3bf4c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fe954f7cd3bf4c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fe954f7cd3bf4c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fe954f7cd3bf4c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fe954f7cd3bf4c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fe954f7cd3bf4c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fe954f7cd3bf4c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fe954f7cd3bf4c6)]
    fn rust_1fe954f7cd3bf4c6(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fe954f7cd3bf4c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fe954f7cd3bf4c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FE954F7CD3BF4C6,
        GROUP_NAME,
        "count_rust_josm_d_d_1fe954f7cd3bf4c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fe954f7cd3bf4c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fe954f7cd3bf4c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fe954f7cd3bf4c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fe954f7cd3bf4c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fe954f7cd3bf4c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fe954f7cd3bf4c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fe954f7cd3bf4c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fe954f7cd3bf4c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fe954f7cd3bf4c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fe954f7cd3bf4c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fe954f7cd3bf4c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fe954f7cd3bf4c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fe954f7cd3bf4c6)]
    fn reference_1fe954f7cd3bf4c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fe954f7cd3bf4c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_23502b7b8fef87c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_23502B7B8FEF87C5,
        GROUP_NAME,
        "count_pcre_elinks_d_d_23502b7b8fef87c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_23502b7b8fef87c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_23502b7b8fef87c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_23502b7b8fef87c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_23502b7b8fef87c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_23502b7b8fef87c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_23502b7b8fef87c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_23502b7b8fef87c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_23502b7b8fef87c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_23502b7b8fef87c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_23502b7b8fef87c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_23502b7b8fef87c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_23502b7b8fef87c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_23502b7b8fef87c5)]
    fn native_23502b7b8fef87c5(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_23502b7b8fef87c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23502b7b8fef87c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23502B7B8FEF87C5,
        GROUP_NAME,
        "count_rust_elinks_d_d_23502b7b8fef87c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23502b7b8fef87c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23502b7b8fef87c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23502b7b8fef87c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23502b7b8fef87c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23502b7b8fef87c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23502b7b8fef87c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23502b7b8fef87c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23502b7b8fef87c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23502b7b8fef87c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23502b7b8fef87c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23502b7b8fef87c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23502b7b8fef87c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23502b7b8fef87c5)]
    fn rust_23502b7b8fef87c5(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23502b7b8fef87c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23502b7b8fef87c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23502B7B8FEF87C5,
        GROUP_NAME,
        "count_rust_elinks_d_d_23502b7b8fef87c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23502b7b8fef87c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23502b7b8fef87c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23502b7b8fef87c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23502b7b8fef87c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23502b7b8fef87c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23502b7b8fef87c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23502b7b8fef87c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23502b7b8fef87c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23502b7b8fef87c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23502b7b8fef87c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23502b7b8fef87c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23502b7b8fef87c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23502b7b8fef87c5)]
    fn reference_23502b7b8fef87c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23502b7b8fef87c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e0eb6be3d822f02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E0EB6BE3D822F02,
        GROUP_NAME,
        "count_pcre_semc_browser_d_d_2e0eb6be3d822f02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e0eb6be3d822f02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e0eb6be3d822f02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e0eb6be3d822f02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e0eb6be3d822f02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e0eb6be3d822f02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e0eb6be3d822f02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e0eb6be3d822f02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e0eb6be3d822f02)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e0eb6be3d822f02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e0eb6be3d822f02)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e0eb6be3d822f02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e0eb6be3d822f02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e0eb6be3d822f02)]
    fn native_2e0eb6be3d822f02(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e0eb6be3d822f02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e0eb6be3d822f02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E0EB6BE3D822F02,
        GROUP_NAME,
        "count_rust_semc_browser_d_d_2e0eb6be3d822f02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e0eb6be3d822f02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e0eb6be3d822f02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e0eb6be3d822f02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e0eb6be3d822f02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e0eb6be3d822f02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e0eb6be3d822f02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e0eb6be3d822f02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e0eb6be3d822f02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e0eb6be3d822f02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e0eb6be3d822f02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e0eb6be3d822f02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e0eb6be3d822f02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e0eb6be3d822f02)]
    fn rust_2e0eb6be3d822f02(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e0eb6be3d822f02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e0eb6be3d822f02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E0EB6BE3D822F02,
        GROUP_NAME,
        "count_rust_semc_browser_d_d_2e0eb6be3d822f02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e0eb6be3d822f02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e0eb6be3d822f02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e0eb6be3d822f02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e0eb6be3d822f02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e0eb6be3d822f02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e0eb6be3d822f02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e0eb6be3d822f02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e0eb6be3d822f02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e0eb6be3d822f02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e0eb6be3d822f02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e0eb6be3d822f02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e0eb6be3d822f02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e0eb6be3d822f02)]
    fn reference_2e0eb6be3d822f02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e0eb6be3d822f02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3911cb3deb024581(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3911CB3DEB024581,
        GROUP_NAME,
        "count_pcre_twitterbot_d_d_3911cb3deb024581"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3911cb3deb024581)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3911cb3deb024581)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3911cb3deb024581)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3911cb3deb024581)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3911cb3deb024581)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3911cb3deb024581)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3911cb3deb024581)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3911cb3deb024581)]
    #[bench::space_run(args = (8usize), setup = setup_native_3911cb3deb024581)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3911cb3deb024581)]
    #[bench::alternating(args = (10usize), setup = setup_native_3911cb3deb024581)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3911cb3deb024581)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3911cb3deb024581)]
    fn native_3911cb3deb024581(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3911cb3deb024581"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3911cb3deb024581(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3911CB3DEB024581,
        GROUP_NAME,
        "count_rust_twitterbot_d_d_3911cb3deb024581"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3911cb3deb024581)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3911cb3deb024581)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3911cb3deb024581)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3911cb3deb024581)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3911cb3deb024581)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3911cb3deb024581)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3911cb3deb024581)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3911cb3deb024581)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3911cb3deb024581)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3911cb3deb024581)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3911cb3deb024581)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3911cb3deb024581)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3911cb3deb024581)]
    fn rust_3911cb3deb024581(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3911cb3deb024581"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3911cb3deb024581(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3911CB3DEB024581,
        GROUP_NAME,
        "count_rust_twitterbot_d_d_3911cb3deb024581"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3911cb3deb024581)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3911cb3deb024581)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3911cb3deb024581)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3911cb3deb024581)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3911cb3deb024581)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3911cb3deb024581)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3911cb3deb024581)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3911cb3deb024581)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3911cb3deb024581)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3911cb3deb024581)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3911cb3deb024581)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3911cb3deb024581)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3911cb3deb024581)]
    fn reference_3911cb3deb024581(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3911cb3deb024581"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40276c31db456e45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40276C31DB456E45,
        GROUP_NAME,
        "count_pcre_fancy_cloud_music_d_40276c31db456e45"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40276c31db456e45)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40276c31db456e45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40276c31db456e45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40276c31db456e45)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40276c31db456e45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40276c31db456e45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40276c31db456e45)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40276c31db456e45)]
    #[bench::space_run(args = (8usize), setup = setup_native_40276c31db456e45)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40276c31db456e45)]
    #[bench::alternating(args = (10usize), setup = setup_native_40276c31db456e45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40276c31db456e45)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40276c31db456e45)]
    fn native_40276c31db456e45(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40276c31db456e45"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40276c31db456e45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40276C31DB456E45,
        GROUP_NAME,
        "count_rust_fancy_cloud_music_d_40276c31db456e45"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40276c31db456e45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40276c31db456e45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40276c31db456e45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40276c31db456e45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40276c31db456e45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40276c31db456e45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40276c31db456e45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40276c31db456e45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40276c31db456e45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40276c31db456e45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40276c31db456e45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40276c31db456e45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40276c31db456e45)]
    fn rust_40276c31db456e45(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40276c31db456e45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40276c31db456e45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40276C31DB456E45,
        GROUP_NAME,
        "count_rust_fancy_cloud_music_d_40276c31db456e45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40276c31db456e45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40276c31db456e45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40276c31db456e45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40276c31db456e45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40276c31db456e45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40276c31db456e45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40276c31db456e45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40276c31db456e45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40276c31db456e45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40276c31db456e45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40276c31db456e45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40276c31db456e45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40276c31db456e45)]
    fn reference_40276c31db456e45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40276c31db456e45"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4618b2aaf193836b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4618B2AAF193836B,
        GROUP_NAME,
        "count_pcre_nokiabrowser_d_d_4618b2aaf193836b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4618b2aaf193836b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4618b2aaf193836b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4618b2aaf193836b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4618b2aaf193836b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4618b2aaf193836b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4618b2aaf193836b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4618b2aaf193836b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4618b2aaf193836b)]
    #[bench::space_run(args = (8usize), setup = setup_native_4618b2aaf193836b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4618b2aaf193836b)]
    #[bench::alternating(args = (10usize), setup = setup_native_4618b2aaf193836b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4618b2aaf193836b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4618b2aaf193836b)]
    fn native_4618b2aaf193836b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4618b2aaf193836b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4618b2aaf193836b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4618B2AAF193836B,
        GROUP_NAME,
        "count_rust_nokiabrowser_d_d_4618b2aaf193836b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4618b2aaf193836b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4618b2aaf193836b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4618b2aaf193836b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4618b2aaf193836b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4618b2aaf193836b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4618b2aaf193836b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4618b2aaf193836b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4618b2aaf193836b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4618b2aaf193836b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4618b2aaf193836b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4618b2aaf193836b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4618b2aaf193836b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4618b2aaf193836b)]
    fn rust_4618b2aaf193836b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4618b2aaf193836b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4618b2aaf193836b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4618B2AAF193836B,
        GROUP_NAME,
        "count_rust_nokiabrowser_d_d_4618b2aaf193836b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4618b2aaf193836b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4618b2aaf193836b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4618b2aaf193836b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4618b2aaf193836b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4618b2aaf193836b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4618b2aaf193836b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4618b2aaf193836b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4618b2aaf193836b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4618b2aaf193836b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4618b2aaf193836b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4618b2aaf193836b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4618b2aaf193836b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4618b2aaf193836b)]
    fn reference_4618b2aaf193836b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4618b2aaf193836b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47192fea0c3c08a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47192FEA0C3C08A4,
        GROUP_NAME,
        "count_pcre_ruxitsynthetic_d_d_47192fea0c3c08a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47192fea0c3c08a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47192fea0c3c08a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47192fea0c3c08a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47192fea0c3c08a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47192fea0c3c08a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47192fea0c3c08a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47192fea0c3c08a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47192fea0c3c08a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_47192fea0c3c08a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47192fea0c3c08a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_47192fea0c3c08a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47192fea0c3c08a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47192fea0c3c08a4)]
    fn native_47192fea0c3c08a4(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47192fea0c3c08a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47192fea0c3c08a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47192FEA0C3C08A4,
        GROUP_NAME,
        "count_rust_ruxitsynthetic_d_d_47192fea0c3c08a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47192fea0c3c08a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47192fea0c3c08a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47192fea0c3c08a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47192fea0c3c08a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47192fea0c3c08a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47192fea0c3c08a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47192fea0c3c08a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47192fea0c3c08a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47192fea0c3c08a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47192fea0c3c08a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47192fea0c3c08a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47192fea0c3c08a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47192fea0c3c08a4)]
    fn rust_47192fea0c3c08a4(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47192fea0c3c08a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47192fea0c3c08a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47192FEA0C3C08A4,
        GROUP_NAME,
        "count_rust_ruxitsynthetic_d_d_47192fea0c3c08a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47192fea0c3c08a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47192fea0c3c08a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47192fea0c3c08a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47192fea0c3c08a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47192fea0c3c08a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47192fea0c3c08a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47192fea0c3c08a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47192fea0c3c08a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47192fea0c3c08a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47192fea0c3c08a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47192fea0c3c08a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47192fea0c3c08a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47192fea0c3c08a4)]
    fn reference_47192fea0c3c08a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47192fea0c3c08a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a5f6be063609818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A5F6BE063609818,
        GROUP_NAME,
        "count_pcre_phantom_v_d_d_4a5f6be063609818"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a5f6be063609818)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a5f6be063609818)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a5f6be063609818)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a5f6be063609818)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a5f6be063609818)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a5f6be063609818)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a5f6be063609818)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a5f6be063609818)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a5f6be063609818)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a5f6be063609818)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a5f6be063609818)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a5f6be063609818)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a5f6be063609818)]
    fn native_4a5f6be063609818(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a5f6be063609818"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a5f6be063609818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A5F6BE063609818,
        GROUP_NAME,
        "count_rust_phantom_v_d_d_4a5f6be063609818"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a5f6be063609818)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a5f6be063609818)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a5f6be063609818)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a5f6be063609818)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a5f6be063609818)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a5f6be063609818)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a5f6be063609818)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a5f6be063609818)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a5f6be063609818)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a5f6be063609818)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a5f6be063609818)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a5f6be063609818)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a5f6be063609818)]
    fn rust_4a5f6be063609818(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a5f6be063609818"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a5f6be063609818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A5F6BE063609818,
        GROUP_NAME,
        "count_rust_phantom_v_d_d_4a5f6be063609818"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a5f6be063609818)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a5f6be063609818)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a5f6be063609818)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a5f6be063609818)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a5f6be063609818)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a5f6be063609818)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a5f6be063609818)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a5f6be063609818)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a5f6be063609818)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a5f6be063609818)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a5f6be063609818)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a5f6be063609818)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a5f6be063609818)]
    fn reference_4a5f6be063609818(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a5f6be063609818"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bcb39919aac2474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BCB39919AAC2474,
        GROUP_NAME,
        "count_pcre_kindle_d_d_4bcb39919aac2474"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bcb39919aac2474)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bcb39919aac2474)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bcb39919aac2474)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bcb39919aac2474)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bcb39919aac2474)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bcb39919aac2474)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bcb39919aac2474)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bcb39919aac2474)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bcb39919aac2474)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bcb39919aac2474)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bcb39919aac2474)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bcb39919aac2474)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bcb39919aac2474)]
    fn native_4bcb39919aac2474(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bcb39919aac2474"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bcb39919aac2474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BCB39919AAC2474,
        GROUP_NAME,
        "count_rust_kindle_d_d_4bcb39919aac2474"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bcb39919aac2474)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bcb39919aac2474)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bcb39919aac2474)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bcb39919aac2474)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bcb39919aac2474)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bcb39919aac2474)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bcb39919aac2474)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bcb39919aac2474)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bcb39919aac2474)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bcb39919aac2474)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bcb39919aac2474)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bcb39919aac2474)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bcb39919aac2474)]
    fn rust_4bcb39919aac2474(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bcb39919aac2474"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bcb39919aac2474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BCB39919AAC2474,
        GROUP_NAME,
        "count_rust_kindle_d_d_4bcb39919aac2474"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bcb39919aac2474)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bcb39919aac2474)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bcb39919aac2474)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bcb39919aac2474)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bcb39919aac2474)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bcb39919aac2474)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bcb39919aac2474)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bcb39919aac2474)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bcb39919aac2474)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bcb39919aac2474)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bcb39919aac2474)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bcb39919aac2474)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bcb39919aac2474)]
    fn reference_4bcb39919aac2474(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bcb39919aac2474"
        );
        std::hint::black_box(result)
    }
    fn setup_native_584d865c220e65ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_584D865C220E65EA,
        GROUP_NAME,
        "count_pcre_rss_radio_d_d_584d865c220e65ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_584d865c220e65ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_584d865c220e65ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_584d865c220e65ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_584d865c220e65ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_584d865c220e65ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_584d865c220e65ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_584d865c220e65ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_584d865c220e65ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_584d865c220e65ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_584d865c220e65ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_584d865c220e65ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_584d865c220e65ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_584d865c220e65ea)]
    fn native_584d865c220e65ea(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_584d865c220e65ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_584d865c220e65ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_584D865C220E65EA,
        GROUP_NAME,
        "count_rust_rss_radio_d_d_584d865c220e65ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_584d865c220e65ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_584d865c220e65ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_584d865c220e65ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_584d865c220e65ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_584d865c220e65ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_584d865c220e65ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_584d865c220e65ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_584d865c220e65ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_584d865c220e65ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_584d865c220e65ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_584d865c220e65ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_584d865c220e65ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_584d865c220e65ea)]
    fn rust_584d865c220e65ea(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_584d865c220e65ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_584d865c220e65ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_584D865C220E65EA,
        GROUP_NAME,
        "count_rust_rss_radio_d_d_584d865c220e65ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_584d865c220e65ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_584d865c220e65ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_584d865c220e65ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_584d865c220e65ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_584d865c220e65ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_584d865c220e65ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_584d865c220e65ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_584d865c220e65ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_584d865c220e65ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_584d865c220e65ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_584d865c220e65ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_584d865c220e65ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_584d865c220e65ea)]
    fn reference_584d865c220e65ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_584d865c220e65ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b03adce6d15c926(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B03ADCE6D15C926,
        GROUP_NAME,
        "count_pcre_se_2_x_metasr_5b03adce6d15c926"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b03adce6d15c926)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b03adce6d15c926)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b03adce6d15c926)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b03adce6d15c926)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b03adce6d15c926)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b03adce6d15c926)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b03adce6d15c926)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b03adce6d15c926)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b03adce6d15c926)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b03adce6d15c926)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b03adce6d15c926)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b03adce6d15c926)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b03adce6d15c926)]
    fn native_5b03adce6d15c926(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b03adce6d15c926"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b03adce6d15c926(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B03ADCE6D15C926,
        GROUP_NAME,
        "count_rust_se_2_x_metasr_5b03adce6d15c926"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b03adce6d15c926)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b03adce6d15c926)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b03adce6d15c926)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b03adce6d15c926)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b03adce6d15c926)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b03adce6d15c926)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b03adce6d15c926)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b03adce6d15c926)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b03adce6d15c926)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b03adce6d15c926)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b03adce6d15c926)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b03adce6d15c926)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b03adce6d15c926)]
    fn rust_5b03adce6d15c926(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b03adce6d15c926"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b03adce6d15c926(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B03ADCE6D15C926,
        GROUP_NAME,
        "count_rust_se_2_x_metasr_5b03adce6d15c926"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b03adce6d15c926)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b03adce6d15c926)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b03adce6d15c926)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b03adce6d15c926)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b03adce6d15c926)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b03adce6d15c926)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b03adce6d15c926)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b03adce6d15c926)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b03adce6d15c926)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b03adce6d15c926)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b03adce6d15c926)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b03adce6d15c926)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b03adce6d15c926)]
    fn reference_5b03adce6d15c926(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b03adce6d15c926"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61a44f8c28c17833(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_61A44F8C28C17833,
        GROUP_NAME,
        "count_pcre_phx_d_d_61a44f8c28c17833"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_61a44f8c28c17833)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61a44f8c28c17833)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61a44f8c28c17833)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61a44f8c28c17833)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61a44f8c28c17833)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61a44f8c28c17833)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61a44f8c28c17833)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61a44f8c28c17833)]
    #[bench::space_run(args = (8usize), setup = setup_native_61a44f8c28c17833)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61a44f8c28c17833)]
    #[bench::alternating(args = (10usize), setup = setup_native_61a44f8c28c17833)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61a44f8c28c17833)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61a44f8c28c17833)]
    fn native_61a44f8c28c17833(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61a44f8c28c17833"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61a44f8c28c17833(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61A44F8C28C17833,
        GROUP_NAME,
        "count_rust_phx_d_d_61a44f8c28c17833"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61a44f8c28c17833)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61a44f8c28c17833)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61a44f8c28c17833)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61a44f8c28c17833)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61a44f8c28c17833)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61a44f8c28c17833)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61a44f8c28c17833)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61a44f8c28c17833)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61a44f8c28c17833)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61a44f8c28c17833)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61a44f8c28c17833)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61a44f8c28c17833)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61a44f8c28c17833)]
    fn rust_61a44f8c28c17833(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61a44f8c28c17833"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61a44f8c28c17833(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61A44F8C28C17833,
        GROUP_NAME,
        "count_rust_phx_d_d_61a44f8c28c17833"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61a44f8c28c17833)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61a44f8c28c17833)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61a44f8c28c17833)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61a44f8c28c17833)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61a44f8c28c17833)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61a44f8c28c17833)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61a44f8c28c17833)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61a44f8c28c17833)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61a44f8c28c17833)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61a44f8c28c17833)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61a44f8c28c17833)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61a44f8c28c17833)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61a44f8c28c17833)]
    fn reference_61a44f8c28c17833(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61a44f8c28c17833"
        );
        std::hint::black_box(result)
    }
    fn setup_native_640ed27bbba3960a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_640ED27BBBA3960A,
        GROUP_NAME,
        "count_pcre_pre_d_d_640ed27bbba3960a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_640ed27bbba3960a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_640ed27bbba3960a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_640ed27bbba3960a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_640ed27bbba3960a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_640ed27bbba3960a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_640ed27bbba3960a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_640ed27bbba3960a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_640ed27bbba3960a)]
    #[bench::space_run(args = (8usize), setup = setup_native_640ed27bbba3960a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_640ed27bbba3960a)]
    #[bench::alternating(args = (10usize), setup = setup_native_640ed27bbba3960a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_640ed27bbba3960a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_640ed27bbba3960a)]
    fn native_640ed27bbba3960a(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_640ed27bbba3960a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_640ed27bbba3960a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_640ED27BBBA3960A,
        GROUP_NAME,
        "count_rust_pre_d_d_640ed27bbba3960a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_640ed27bbba3960a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_640ed27bbba3960a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_640ed27bbba3960a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_640ed27bbba3960a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_640ed27bbba3960a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_640ed27bbba3960a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_640ed27bbba3960a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_640ed27bbba3960a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_640ed27bbba3960a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_640ed27bbba3960a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_640ed27bbba3960a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_640ed27bbba3960a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_640ed27bbba3960a)]
    fn rust_640ed27bbba3960a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_640ed27bbba3960a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_640ed27bbba3960a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_640ED27BBBA3960A,
        GROUP_NAME,
        "count_rust_pre_d_d_640ed27bbba3960a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_640ed27bbba3960a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_640ed27bbba3960a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_640ed27bbba3960a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_640ed27bbba3960a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_640ed27bbba3960a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_640ed27bbba3960a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_640ed27bbba3960a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_640ed27bbba3960a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_640ed27bbba3960a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_640ed27bbba3960a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_640ed27bbba3960a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_640ed27bbba3960a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_640ed27bbba3960a)]
    fn reference_640ed27bbba3960a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_640ed27bbba3960a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66cc1b9bae33706b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66CC1B9BAE33706B,
        GROUP_NAME,
        "count_pcre_thano_d_d_66cc1b9bae33706b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66cc1b9bae33706b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66cc1b9bae33706b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66cc1b9bae33706b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66cc1b9bae33706b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66cc1b9bae33706b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66cc1b9bae33706b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66cc1b9bae33706b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66cc1b9bae33706b)]
    #[bench::space_run(args = (8usize), setup = setup_native_66cc1b9bae33706b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66cc1b9bae33706b)]
    #[bench::alternating(args = (10usize), setup = setup_native_66cc1b9bae33706b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66cc1b9bae33706b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66cc1b9bae33706b)]
    fn native_66cc1b9bae33706b(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66cc1b9bae33706b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66cc1b9bae33706b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66CC1B9BAE33706B,
        GROUP_NAME,
        "count_rust_thano_d_d_66cc1b9bae33706b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66cc1b9bae33706b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66cc1b9bae33706b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66cc1b9bae33706b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66cc1b9bae33706b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66cc1b9bae33706b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66cc1b9bae33706b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66cc1b9bae33706b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66cc1b9bae33706b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66cc1b9bae33706b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66cc1b9bae33706b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66cc1b9bae33706b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66cc1b9bae33706b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66cc1b9bae33706b)]
    fn rust_66cc1b9bae33706b(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66cc1b9bae33706b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66cc1b9bae33706b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66CC1B9BAE33706B,
        GROUP_NAME,
        "count_rust_thano_d_d_66cc1b9bae33706b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66cc1b9bae33706b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66cc1b9bae33706b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66cc1b9bae33706b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66cc1b9bae33706b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66cc1b9bae33706b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66cc1b9bae33706b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66cc1b9bae33706b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66cc1b9bae33706b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66cc1b9bae33706b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66cc1b9bae33706b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66cc1b9bae33706b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66cc1b9bae33706b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66cc1b9bae33706b)]
    fn reference_66cc1b9bae33706b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66cc1b9bae33706b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_71aec6a592f7016c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_71AEC6A592F7016C,
        GROUP_NAME,
        "count_pcre_python_requests_d_d_71aec6a592f7016c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_71aec6a592f7016c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_71aec6a592f7016c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_71aec6a592f7016c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_71aec6a592f7016c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_71aec6a592f7016c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_71aec6a592f7016c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_71aec6a592f7016c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_71aec6a592f7016c)]
    #[bench::space_run(args = (8usize), setup = setup_native_71aec6a592f7016c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_71aec6a592f7016c)]
    #[bench::alternating(args = (10usize), setup = setup_native_71aec6a592f7016c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_71aec6a592f7016c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_71aec6a592f7016c)]
    fn native_71aec6a592f7016c(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_71aec6a592f7016c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71aec6a592f7016c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71AEC6A592F7016C,
        GROUP_NAME,
        "count_rust_python_requests_d_d_71aec6a592f7016c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71aec6a592f7016c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71aec6a592f7016c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71aec6a592f7016c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71aec6a592f7016c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71aec6a592f7016c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71aec6a592f7016c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71aec6a592f7016c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71aec6a592f7016c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71aec6a592f7016c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71aec6a592f7016c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71aec6a592f7016c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71aec6a592f7016c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71aec6a592f7016c)]
    fn rust_71aec6a592f7016c(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71aec6a592f7016c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71aec6a592f7016c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71AEC6A592F7016C,
        GROUP_NAME,
        "count_rust_python_requests_d_d_71aec6a592f7016c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71aec6a592f7016c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71aec6a592f7016c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71aec6a592f7016c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71aec6a592f7016c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71aec6a592f7016c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71aec6a592f7016c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71aec6a592f7016c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71aec6a592f7016c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71aec6a592f7016c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71aec6a592f7016c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71aec6a592f7016c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71aec6a592f7016c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71aec6a592f7016c)]
    fn reference_71aec6a592f7016c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71aec6a592f7016c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78f834d937324295(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78F834D937324295,
        GROUP_NAME,
        "count_pcre_tableau_d_d_78f834d937324295"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78f834d937324295)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78f834d937324295)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78f834d937324295)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78f834d937324295)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78f834d937324295)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78f834d937324295)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78f834d937324295)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78f834d937324295)]
    #[bench::space_run(args = (8usize), setup = setup_native_78f834d937324295)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78f834d937324295)]
    #[bench::alternating(args = (10usize), setup = setup_native_78f834d937324295)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78f834d937324295)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78f834d937324295)]
    fn native_78f834d937324295(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78f834d937324295"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78f834d937324295(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78F834D937324295,
        GROUP_NAME,
        "count_rust_tableau_d_d_78f834d937324295"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78f834d937324295)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78f834d937324295)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78f834d937324295)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78f834d937324295)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78f834d937324295)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78f834d937324295)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78f834d937324295)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78f834d937324295)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78f834d937324295)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78f834d937324295)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78f834d937324295)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78f834d937324295)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78f834d937324295)]
    fn rust_78f834d937324295(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78f834d937324295"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78f834d937324295(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78F834D937324295,
        GROUP_NAME,
        "count_rust_tableau_d_d_78f834d937324295"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78f834d937324295)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78f834d937324295)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78f834d937324295)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78f834d937324295)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78f834d937324295)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78f834d937324295)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78f834d937324295)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78f834d937324295)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78f834d937324295)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78f834d937324295)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78f834d937324295)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78f834d937324295)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78f834d937324295)]
    fn reference_78f834d937324295(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78f834d937324295"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e7d78e56ae03572(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E7D78E56AE03572,
        GROUP_NAME,
        "count_pcre_slp_browser_d_d_7e7d78e56ae03572"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e7d78e56ae03572)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e7d78e56ae03572)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e7d78e56ae03572)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e7d78e56ae03572)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e7d78e56ae03572)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e7d78e56ae03572)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e7d78e56ae03572)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e7d78e56ae03572)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e7d78e56ae03572)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e7d78e56ae03572)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e7d78e56ae03572)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e7d78e56ae03572)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e7d78e56ae03572)]
    fn native_7e7d78e56ae03572(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e7d78e56ae03572"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e7d78e56ae03572(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E7D78E56AE03572,
        GROUP_NAME,
        "count_rust_slp_browser_d_d_7e7d78e56ae03572"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e7d78e56ae03572)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e7d78e56ae03572)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e7d78e56ae03572)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e7d78e56ae03572)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e7d78e56ae03572)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e7d78e56ae03572)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e7d78e56ae03572)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e7d78e56ae03572)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e7d78e56ae03572)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e7d78e56ae03572)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e7d78e56ae03572)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e7d78e56ae03572)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e7d78e56ae03572)]
    fn rust_7e7d78e56ae03572(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e7d78e56ae03572"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e7d78e56ae03572(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E7D78E56AE03572,
        GROUP_NAME,
        "count_rust_slp_browser_d_d_7e7d78e56ae03572"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e7d78e56ae03572)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e7d78e56ae03572)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e7d78e56ae03572)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e7d78e56ae03572)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e7d78e56ae03572)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e7d78e56ae03572)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e7d78e56ae03572)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e7d78e56ae03572)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e7d78e56ae03572)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e7d78e56ae03572)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e7d78e56ae03572)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e7d78e56ae03572)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e7d78e56ae03572)]
    fn reference_7e7d78e56ae03572(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e7d78e56ae03572"
        );
        std::hint::black_box(result)
    }
    fn setup_native_895c004d562e4ecf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_895C004D562E4ECF,
        GROUP_NAME,
        "count_pcre_links_d_d_895c004d562e4ecf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_895c004d562e4ecf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_895c004d562e4ecf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_895c004d562e4ecf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_895c004d562e4ecf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_895c004d562e4ecf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_895c004d562e4ecf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_895c004d562e4ecf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_895c004d562e4ecf)]
    #[bench::space_run(args = (8usize), setup = setup_native_895c004d562e4ecf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_895c004d562e4ecf)]
    #[bench::alternating(args = (10usize), setup = setup_native_895c004d562e4ecf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_895c004d562e4ecf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_895c004d562e4ecf)]
    fn native_895c004d562e4ecf(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_895c004d562e4ecf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_895c004d562e4ecf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_895C004D562E4ECF,
        GROUP_NAME,
        "count_rust_links_d_d_895c004d562e4ecf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_895c004d562e4ecf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_895c004d562e4ecf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_895c004d562e4ecf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_895c004d562e4ecf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_895c004d562e4ecf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_895c004d562e4ecf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_895c004d562e4ecf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_895c004d562e4ecf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_895c004d562e4ecf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_895c004d562e4ecf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_895c004d562e4ecf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_895c004d562e4ecf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_895c004d562e4ecf)]
    fn rust_895c004d562e4ecf(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_895c004d562e4ecf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_895c004d562e4ecf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_895C004D562E4ECF,
        GROUP_NAME,
        "count_rust_links_d_d_895c004d562e4ecf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_895c004d562e4ecf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_895c004d562e4ecf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_895c004d562e4ecf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_895c004d562e4ecf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_895c004d562e4ecf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_895c004d562e4ecf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_895c004d562e4ecf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_895c004d562e4ecf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_895c004d562e4ecf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_895c004d562e4ecf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_895c004d562e4ecf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_895c004d562e4ecf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_895c004d562e4ecf)]
    fn reference_895c004d562e4ecf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_895c004d562e4ecf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b5a93ec33069f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B5A93EC33069F1F,
        GROUP_NAME,
        "count_pcre_blazer_d_d_8b5a93ec33069f1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b5a93ec33069f1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b5a93ec33069f1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b5a93ec33069f1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b5a93ec33069f1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b5a93ec33069f1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b5a93ec33069f1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b5a93ec33069f1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b5a93ec33069f1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b5a93ec33069f1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b5a93ec33069f1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b5a93ec33069f1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b5a93ec33069f1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b5a93ec33069f1f)]
    fn native_8b5a93ec33069f1f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b5a93ec33069f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b5a93ec33069f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B5A93EC33069F1F,
        GROUP_NAME,
        "count_rust_blazer_d_d_8b5a93ec33069f1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b5a93ec33069f1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b5a93ec33069f1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b5a93ec33069f1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b5a93ec33069f1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b5a93ec33069f1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b5a93ec33069f1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b5a93ec33069f1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b5a93ec33069f1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b5a93ec33069f1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b5a93ec33069f1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b5a93ec33069f1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b5a93ec33069f1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b5a93ec33069f1f)]
    fn rust_8b5a93ec33069f1f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b5a93ec33069f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b5a93ec33069f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B5A93EC33069F1F,
        GROUP_NAME,
        "count_rust_blazer_d_d_8b5a93ec33069f1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b5a93ec33069f1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b5a93ec33069f1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b5a93ec33069f1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b5a93ec33069f1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b5a93ec33069f1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b5a93ec33069f1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b5a93ec33069f1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b5a93ec33069f1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b5a93ec33069f1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b5a93ec33069f1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b5a93ec33069f1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b5a93ec33069f1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b5a93ec33069f1f)]
    fn reference_8b5a93ec33069f1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b5a93ec33069f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e6ccd270d0b3f3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E6CCD270D0B3F3B,
        GROUP_NAME,
        "count_pcre_newrelicpinger_d_d_8e6ccd270d0b3f3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e6ccd270d0b3f3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e6ccd270d0b3f3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e6ccd270d0b3f3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e6ccd270d0b3f3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e6ccd270d0b3f3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e6ccd270d0b3f3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e6ccd270d0b3f3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e6ccd270d0b3f3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e6ccd270d0b3f3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e6ccd270d0b3f3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e6ccd270d0b3f3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e6ccd270d0b3f3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e6ccd270d0b3f3b)]
    fn native_8e6ccd270d0b3f3b(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e6ccd270d0b3f3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e6ccd270d0b3f3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E6CCD270D0B3F3B,
        GROUP_NAME,
        "count_rust_newrelicpinger_d_d_8e6ccd270d0b3f3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e6ccd270d0b3f3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e6ccd270d0b3f3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e6ccd270d0b3f3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e6ccd270d0b3f3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e6ccd270d0b3f3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e6ccd270d0b3f3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e6ccd270d0b3f3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e6ccd270d0b3f3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e6ccd270d0b3f3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e6ccd270d0b3f3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e6ccd270d0b3f3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e6ccd270d0b3f3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e6ccd270d0b3f3b)]
    fn rust_8e6ccd270d0b3f3b(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e6ccd270d0b3f3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e6ccd270d0b3f3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E6CCD270D0B3F3B,
        GROUP_NAME,
        "count_rust_newrelicpinger_d_d_8e6ccd270d0b3f3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e6ccd270d0b3f3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e6ccd270d0b3f3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e6ccd270d0b3f3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e6ccd270d0b3f3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e6ccd270d0b3f3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e6ccd270d0b3f3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e6ccd270d0b3f3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e6ccd270d0b3f3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e6ccd270d0b3f3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e6ccd270d0b3f3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e6ccd270d0b3f3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e6ccd270d0b3f3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e6ccd270d0b3f3b)]
    fn reference_8e6ccd270d0b3f3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e6ccd270d0b3f3b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93a16cf7a8465b2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93A16CF7A8465B2F,
        GROUP_NAME,
        "count_pcre_colt_d_d_93a16cf7a8465b2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93a16cf7a8465b2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93a16cf7a8465b2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93a16cf7a8465b2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93a16cf7a8465b2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93a16cf7a8465b2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93a16cf7a8465b2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93a16cf7a8465b2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93a16cf7a8465b2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_93a16cf7a8465b2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93a16cf7a8465b2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_93a16cf7a8465b2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93a16cf7a8465b2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93a16cf7a8465b2f)]
    fn native_93a16cf7a8465b2f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93a16cf7a8465b2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93a16cf7a8465b2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93A16CF7A8465B2F,
        GROUP_NAME,
        "count_rust_colt_d_d_93a16cf7a8465b2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93a16cf7a8465b2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93a16cf7a8465b2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93a16cf7a8465b2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93a16cf7a8465b2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93a16cf7a8465b2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93a16cf7a8465b2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93a16cf7a8465b2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93a16cf7a8465b2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93a16cf7a8465b2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93a16cf7a8465b2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93a16cf7a8465b2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93a16cf7a8465b2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93a16cf7a8465b2f)]
    fn rust_93a16cf7a8465b2f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93a16cf7a8465b2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93a16cf7a8465b2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93A16CF7A8465B2F,
        GROUP_NAME,
        "count_rust_colt_d_d_93a16cf7a8465b2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93a16cf7a8465b2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93a16cf7a8465b2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93a16cf7a8465b2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93a16cf7a8465b2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93a16cf7a8465b2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93a16cf7a8465b2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93a16cf7a8465b2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93a16cf7a8465b2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93a16cf7a8465b2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93a16cf7a8465b2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93a16cf7a8465b2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93a16cf7a8465b2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93a16cf7a8465b2f)]
    fn reference_93a16cf7a8465b2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93a16cf7a8465b2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9822a9f85a038b63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9822A9F85A038B63,
        GROUP_NAME,
        "count_pcre_qtweb_internet_browser_d_9822a9f85a038b63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9822a9f85a038b63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9822a9f85a038b63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9822a9f85a038b63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9822a9f85a038b63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9822a9f85a038b63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9822a9f85a038b63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9822a9f85a038b63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9822a9f85a038b63)]
    #[bench::space_run(args = (8usize), setup = setup_native_9822a9f85a038b63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9822a9f85a038b63)]
    #[bench::alternating(args = (10usize), setup = setup_native_9822a9f85a038b63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9822a9f85a038b63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9822a9f85a038b63)]
    fn native_9822a9f85a038b63(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9822a9f85a038b63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9822a9f85a038b63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9822A9F85A038B63,
        GROUP_NAME,
        "count_rust_qtweb_internet_browser_d_9822a9f85a038b63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9822a9f85a038b63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9822a9f85a038b63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9822a9f85a038b63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9822a9f85a038b63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9822a9f85a038b63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9822a9f85a038b63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9822a9f85a038b63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9822a9f85a038b63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9822a9f85a038b63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9822a9f85a038b63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9822a9f85a038b63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9822a9f85a038b63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9822a9f85a038b63)]
    fn rust_9822a9f85a038b63(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9822a9f85a038b63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9822a9f85a038b63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9822A9F85A038B63,
        GROUP_NAME,
        "count_rust_qtweb_internet_browser_d_9822a9f85a038b63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9822a9f85a038b63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9822a9f85a038b63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9822a9f85a038b63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9822a9f85a038b63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9822a9f85a038b63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9822a9f85a038b63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9822a9f85a038b63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9822a9f85a038b63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9822a9f85a038b63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9822a9f85a038b63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9822a9f85a038b63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9822a9f85a038b63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9822a9f85a038b63)]
    fn reference_9822a9f85a038b63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9822a9f85a038b63"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98e8fd2333696734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98E8FD2333696734,
        GROUP_NAME,
        "count_pcre_ladybird_d_d_98e8fd2333696734"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98e8fd2333696734)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98e8fd2333696734)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98e8fd2333696734)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98e8fd2333696734)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98e8fd2333696734)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98e8fd2333696734)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98e8fd2333696734)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98e8fd2333696734)]
    #[bench::space_run(args = (8usize), setup = setup_native_98e8fd2333696734)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98e8fd2333696734)]
    #[bench::alternating(args = (10usize), setup = setup_native_98e8fd2333696734)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98e8fd2333696734)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98e8fd2333696734)]
    fn native_98e8fd2333696734(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98e8fd2333696734"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98e8fd2333696734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98E8FD2333696734,
        GROUP_NAME,
        "count_rust_ladybird_d_d_98e8fd2333696734"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98e8fd2333696734)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98e8fd2333696734)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98e8fd2333696734)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98e8fd2333696734)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98e8fd2333696734)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98e8fd2333696734)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98e8fd2333696734)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98e8fd2333696734)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98e8fd2333696734)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98e8fd2333696734)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98e8fd2333696734)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98e8fd2333696734)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98e8fd2333696734)]
    fn rust_98e8fd2333696734(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98e8fd2333696734"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98e8fd2333696734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98E8FD2333696734,
        GROUP_NAME,
        "count_rust_ladybird_d_d_98e8fd2333696734"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98e8fd2333696734)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98e8fd2333696734)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98e8fd2333696734)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98e8fd2333696734)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98e8fd2333696734)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98e8fd2333696734)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98e8fd2333696734)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98e8fd2333696734)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98e8fd2333696734)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98e8fd2333696734)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98e8fd2333696734)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98e8fd2333696734)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98e8fd2333696734)]
    fn reference_98e8fd2333696734(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98e8fd2333696734"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1f54b033e718be0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1F54B033E718BE0,
        GROUP_NAME,
        "count_pcre_omniweb_v_d_d_a1f54b033e718be0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1f54b033e718be0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1f54b033e718be0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1f54b033e718be0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1f54b033e718be0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1f54b033e718be0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1f54b033e718be0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1f54b033e718be0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1f54b033e718be0)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1f54b033e718be0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1f54b033e718be0)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1f54b033e718be0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1f54b033e718be0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1f54b033e718be0)]
    fn native_a1f54b033e718be0(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1f54b033e718be0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1f54b033e718be0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1F54B033E718BE0,
        GROUP_NAME,
        "count_rust_omniweb_v_d_d_a1f54b033e718be0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1f54b033e718be0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1f54b033e718be0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1f54b033e718be0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1f54b033e718be0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1f54b033e718be0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1f54b033e718be0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1f54b033e718be0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1f54b033e718be0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1f54b033e718be0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1f54b033e718be0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1f54b033e718be0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1f54b033e718be0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1f54b033e718be0)]
    fn rust_a1f54b033e718be0(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1f54b033e718be0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1f54b033e718be0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1F54B033E718BE0,
        GROUP_NAME,
        "count_rust_omniweb_v_d_d_a1f54b033e718be0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1f54b033e718be0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1f54b033e718be0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1f54b033e718be0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1f54b033e718be0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1f54b033e718be0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1f54b033e718be0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1f54b033e718be0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1f54b033e718be0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1f54b033e718be0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1f54b033e718be0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1f54b033e718be0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1f54b033e718be0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1f54b033e718be0)]
    fn reference_a1f54b033e718be0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1f54b033e718be0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2ed31a9c65972b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2ED31A9C65972B1,
        GROUP_NAME,
        "count_pcre_embider_d_d_a2ed31a9c65972b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2ed31a9c65972b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2ed31a9c65972b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2ed31a9c65972b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2ed31a9c65972b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2ed31a9c65972b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2ed31a9c65972b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2ed31a9c65972b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2ed31a9c65972b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2ed31a9c65972b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2ed31a9c65972b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2ed31a9c65972b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2ed31a9c65972b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2ed31a9c65972b1)]
    fn native_a2ed31a9c65972b1(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2ed31a9c65972b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2ed31a9c65972b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2ED31A9C65972B1,
        GROUP_NAME,
        "count_rust_embider_d_d_a2ed31a9c65972b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2ed31a9c65972b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2ed31a9c65972b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2ed31a9c65972b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2ed31a9c65972b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2ed31a9c65972b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2ed31a9c65972b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2ed31a9c65972b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2ed31a9c65972b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2ed31a9c65972b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2ed31a9c65972b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2ed31a9c65972b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2ed31a9c65972b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2ed31a9c65972b1)]
    fn rust_a2ed31a9c65972b1(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2ed31a9c65972b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2ed31a9c65972b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2ED31A9C65972B1,
        GROUP_NAME,
        "count_rust_embider_d_d_a2ed31a9c65972b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2ed31a9c65972b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2ed31a9c65972b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2ed31a9c65972b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2ed31a9c65972b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2ed31a9c65972b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2ed31a9c65972b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2ed31a9c65972b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2ed31a9c65972b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2ed31a9c65972b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2ed31a9c65972b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2ed31a9c65972b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2ed31a9c65972b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2ed31a9c65972b1)]
    fn reference_a2ed31a9c65972b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2ed31a9c65972b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a669ed44e54acca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A669ED44E54ACCA8,
        GROUP_NAME,
        "count_pcre_myibrow_d_d_a669ed44e54acca8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a669ed44e54acca8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a669ed44e54acca8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a669ed44e54acca8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a669ed44e54acca8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a669ed44e54acca8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a669ed44e54acca8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a669ed44e54acca8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a669ed44e54acca8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a669ed44e54acca8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a669ed44e54acca8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a669ed44e54acca8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a669ed44e54acca8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a669ed44e54acca8)]
    fn native_a669ed44e54acca8(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a669ed44e54acca8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a669ed44e54acca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A669ED44E54ACCA8,
        GROUP_NAME,
        "count_rust_myibrow_d_d_a669ed44e54acca8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a669ed44e54acca8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a669ed44e54acca8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a669ed44e54acca8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a669ed44e54acca8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a669ed44e54acca8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a669ed44e54acca8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a669ed44e54acca8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a669ed44e54acca8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a669ed44e54acca8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a669ed44e54acca8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a669ed44e54acca8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a669ed44e54acca8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a669ed44e54acca8)]
    fn rust_a669ed44e54acca8(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a669ed44e54acca8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a669ed44e54acca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A669ED44E54ACCA8,
        GROUP_NAME,
        "count_rust_myibrow_d_d_a669ed44e54acca8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a669ed44e54acca8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a669ed44e54acca8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a669ed44e54acca8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a669ed44e54acca8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a669ed44e54acca8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a669ed44e54acca8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a669ed44e54acca8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a669ed44e54acca8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a669ed44e54acca8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a669ed44e54acca8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a669ed44e54acca8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a669ed44e54acca8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a669ed44e54acca8)]
    fn reference_a669ed44e54acca8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a669ed44e54acca8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9a4d08e88e30342(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9A4D08E88E30342,
        GROUP_NAME,
        "count_pcre_series60_d_d_a9a4d08e88e30342"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9a4d08e88e30342)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9a4d08e88e30342)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9a4d08e88e30342)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9a4d08e88e30342)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9a4d08e88e30342)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9a4d08e88e30342)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9a4d08e88e30342)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9a4d08e88e30342)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9a4d08e88e30342)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9a4d08e88e30342)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9a4d08e88e30342)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9a4d08e88e30342)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9a4d08e88e30342)]
    fn native_a9a4d08e88e30342(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9a4d08e88e30342"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9a4d08e88e30342(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9A4D08E88E30342,
        GROUP_NAME,
        "count_rust_series60_d_d_a9a4d08e88e30342"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9a4d08e88e30342)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9a4d08e88e30342)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9a4d08e88e30342)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9a4d08e88e30342)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9a4d08e88e30342)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9a4d08e88e30342)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9a4d08e88e30342)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9a4d08e88e30342)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9a4d08e88e30342)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9a4d08e88e30342)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9a4d08e88e30342)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9a4d08e88e30342)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9a4d08e88e30342)]
    fn rust_a9a4d08e88e30342(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9a4d08e88e30342"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9a4d08e88e30342(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9A4D08E88E30342,
        GROUP_NAME,
        "count_rust_series60_d_d_a9a4d08e88e30342"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9a4d08e88e30342)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9a4d08e88e30342)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9a4d08e88e30342)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9a4d08e88e30342)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9a4d08e88e30342)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9a4d08e88e30342)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9a4d08e88e30342)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9a4d08e88e30342)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9a4d08e88e30342)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9a4d08e88e30342)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9a4d08e88e30342)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9a4d08e88e30342)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9a4d08e88e30342)]
    fn reference_a9a4d08e88e30342(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9a4d08e88e30342"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b707f1c1a386cb33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B707F1C1A386CB33,
        GROUP_NAME,
        "count_pcre_cita_rss_aggregator_d_b707f1c1a386cb33"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b707f1c1a386cb33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b707f1c1a386cb33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b707f1c1a386cb33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b707f1c1a386cb33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b707f1c1a386cb33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b707f1c1a386cb33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b707f1c1a386cb33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b707f1c1a386cb33)]
    #[bench::space_run(args = (8usize), setup = setup_native_b707f1c1a386cb33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b707f1c1a386cb33)]
    #[bench::alternating(args = (10usize), setup = setup_native_b707f1c1a386cb33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b707f1c1a386cb33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b707f1c1a386cb33)]
    fn native_b707f1c1a386cb33(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b707f1c1a386cb33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b707f1c1a386cb33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B707F1C1A386CB33,
        GROUP_NAME,
        "count_rust_cita_rss_aggregator_d_b707f1c1a386cb33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b707f1c1a386cb33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b707f1c1a386cb33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b707f1c1a386cb33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b707f1c1a386cb33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b707f1c1a386cb33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b707f1c1a386cb33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b707f1c1a386cb33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b707f1c1a386cb33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b707f1c1a386cb33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b707f1c1a386cb33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b707f1c1a386cb33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b707f1c1a386cb33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b707f1c1a386cb33)]
    fn rust_b707f1c1a386cb33(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b707f1c1a386cb33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b707f1c1a386cb33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B707F1C1A386CB33,
        GROUP_NAME,
        "count_rust_cita_rss_aggregator_d_b707f1c1a386cb33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b707f1c1a386cb33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b707f1c1a386cb33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b707f1c1a386cb33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b707f1c1a386cb33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b707f1c1a386cb33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b707f1c1a386cb33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b707f1c1a386cb33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b707f1c1a386cb33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b707f1c1a386cb33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b707f1c1a386cb33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b707f1c1a386cb33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b707f1c1a386cb33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b707f1c1a386cb33)]
    fn reference_b707f1c1a386cb33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b707f1c1a386cb33"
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
                criterion::BenchmarkId::new(NATIVE_09158C6E915CCDD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09158c6e915ccdd4(regime);
                    bencher.iter(|| native_09158c6e915ccdd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09158C6E915CCDD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09158c6e915ccdd4(regime);
                    bencher.iter(|| rust_09158c6e915ccdd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09158C6E915CCDD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09158c6e915ccdd4(regime);
                    bencher.iter(|| reference_09158c6e915ccdd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18CA582553E8B109.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18ca582553e8b109(regime);
                    bencher.iter(|| native_18ca582553e8b109(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18CA582553E8B109.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18ca582553e8b109(regime);
                    bencher.iter(|| rust_18ca582553e8b109(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18CA582553E8B109.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18ca582553e8b109(regime);
                    bencher.iter(|| reference_18ca582553e8b109(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B0A869F019D0A34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b0a869f019d0a34(regime);
                    bencher.iter(|| native_1b0a869f019d0a34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B0A869F019D0A34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b0a869f019d0a34(regime);
                    bencher.iter(|| rust_1b0a869f019d0a34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B0A869F019D0A34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b0a869f019d0a34(regime);
                    bencher.iter(|| reference_1b0a869f019d0a34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C897CB6044CAA8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c897cb6044caa8b(regime);
                    bencher.iter(|| native_1c897cb6044caa8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C897CB6044CAA8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c897cb6044caa8b(regime);
                    bencher.iter(|| rust_1c897cb6044caa8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C897CB6044CAA8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c897cb6044caa8b(regime);
                    bencher.iter(|| reference_1c897cb6044caa8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1FE954F7CD3BF4C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1fe954f7cd3bf4c6(regime);
                    bencher.iter(|| native_1fe954f7cd3bf4c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FE954F7CD3BF4C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fe954f7cd3bf4c6(regime);
                    bencher.iter(|| rust_1fe954f7cd3bf4c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FE954F7CD3BF4C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fe954f7cd3bf4c6(regime);
                    bencher.iter(|| reference_1fe954f7cd3bf4c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_23502B7B8FEF87C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_23502b7b8fef87c5(regime);
                    bencher.iter(|| native_23502b7b8fef87c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23502B7B8FEF87C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23502b7b8fef87c5(regime);
                    bencher.iter(|| rust_23502b7b8fef87c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23502B7B8FEF87C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23502b7b8fef87c5(regime);
                    bencher.iter(|| reference_23502b7b8fef87c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E0EB6BE3D822F02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e0eb6be3d822f02(regime);
                    bencher.iter(|| native_2e0eb6be3d822f02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E0EB6BE3D822F02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e0eb6be3d822f02(regime);
                    bencher.iter(|| rust_2e0eb6be3d822f02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E0EB6BE3D822F02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e0eb6be3d822f02(regime);
                    bencher.iter(|| reference_2e0eb6be3d822f02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3911CB3DEB024581.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3911cb3deb024581(regime);
                    bencher.iter(|| native_3911cb3deb024581(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3911CB3DEB024581.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3911cb3deb024581(regime);
                    bencher.iter(|| rust_3911cb3deb024581(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3911CB3DEB024581.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3911cb3deb024581(regime);
                    bencher.iter(|| reference_3911cb3deb024581(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40276C31DB456E45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40276c31db456e45(regime);
                    bencher.iter(|| native_40276c31db456e45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40276C31DB456E45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40276c31db456e45(regime);
                    bencher.iter(|| rust_40276c31db456e45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40276C31DB456E45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40276c31db456e45(regime);
                    bencher.iter(|| reference_40276c31db456e45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4618B2AAF193836B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4618b2aaf193836b(regime);
                    bencher.iter(|| native_4618b2aaf193836b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4618B2AAF193836B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4618b2aaf193836b(regime);
                    bencher.iter(|| rust_4618b2aaf193836b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4618B2AAF193836B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4618b2aaf193836b(regime);
                    bencher.iter(|| reference_4618b2aaf193836b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47192FEA0C3C08A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47192fea0c3c08a4(regime);
                    bencher.iter(|| native_47192fea0c3c08a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47192FEA0C3C08A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47192fea0c3c08a4(regime);
                    bencher.iter(|| rust_47192fea0c3c08a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47192FEA0C3C08A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47192fea0c3c08a4(regime);
                    bencher.iter(|| reference_47192fea0c3c08a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A5F6BE063609818.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a5f6be063609818(regime);
                    bencher.iter(|| native_4a5f6be063609818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A5F6BE063609818.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a5f6be063609818(regime);
                    bencher.iter(|| rust_4a5f6be063609818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A5F6BE063609818.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a5f6be063609818(regime);
                    bencher.iter(|| reference_4a5f6be063609818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BCB39919AAC2474.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bcb39919aac2474(regime);
                    bencher.iter(|| native_4bcb39919aac2474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BCB39919AAC2474.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bcb39919aac2474(regime);
                    bencher.iter(|| rust_4bcb39919aac2474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BCB39919AAC2474.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bcb39919aac2474(regime);
                    bencher.iter(|| reference_4bcb39919aac2474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_584D865C220E65EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_584d865c220e65ea(regime);
                    bencher.iter(|| native_584d865c220e65ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_584D865C220E65EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_584d865c220e65ea(regime);
                    bencher.iter(|| rust_584d865c220e65ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_584D865C220E65EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_584d865c220e65ea(regime);
                    bencher.iter(|| reference_584d865c220e65ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B03ADCE6D15C926.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b03adce6d15c926(regime);
                    bencher.iter(|| native_5b03adce6d15c926(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B03ADCE6D15C926.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b03adce6d15c926(regime);
                    bencher.iter(|| rust_5b03adce6d15c926(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B03ADCE6D15C926.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b03adce6d15c926(regime);
                    bencher.iter(|| reference_5b03adce6d15c926(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61A44F8C28C17833.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61a44f8c28c17833(regime);
                    bencher.iter(|| native_61a44f8c28c17833(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61A44F8C28C17833.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61a44f8c28c17833(regime);
                    bencher.iter(|| rust_61a44f8c28c17833(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61A44F8C28C17833.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61a44f8c28c17833(regime);
                    bencher.iter(|| reference_61a44f8c28c17833(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_640ED27BBBA3960A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_640ed27bbba3960a(regime);
                    bencher.iter(|| native_640ed27bbba3960a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_640ED27BBBA3960A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_640ed27bbba3960a(regime);
                    bencher.iter(|| rust_640ed27bbba3960a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_640ED27BBBA3960A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_640ed27bbba3960a(regime);
                    bencher.iter(|| reference_640ed27bbba3960a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66CC1B9BAE33706B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66cc1b9bae33706b(regime);
                    bencher.iter(|| native_66cc1b9bae33706b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66CC1B9BAE33706B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66cc1b9bae33706b(regime);
                    bencher.iter(|| rust_66cc1b9bae33706b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66CC1B9BAE33706B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66cc1b9bae33706b(regime);
                    bencher.iter(|| reference_66cc1b9bae33706b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_71AEC6A592F7016C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_71aec6a592f7016c(regime);
                    bencher.iter(|| native_71aec6a592f7016c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71AEC6A592F7016C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71aec6a592f7016c(regime);
                    bencher.iter(|| rust_71aec6a592f7016c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71AEC6A592F7016C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71aec6a592f7016c(regime);
                    bencher.iter(|| reference_71aec6a592f7016c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78F834D937324295.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78f834d937324295(regime);
                    bencher.iter(|| native_78f834d937324295(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78F834D937324295.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78f834d937324295(regime);
                    bencher.iter(|| rust_78f834d937324295(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78F834D937324295.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78f834d937324295(regime);
                    bencher.iter(|| reference_78f834d937324295(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E7D78E56AE03572.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e7d78e56ae03572(regime);
                    bencher.iter(|| native_7e7d78e56ae03572(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E7D78E56AE03572.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e7d78e56ae03572(regime);
                    bencher.iter(|| rust_7e7d78e56ae03572(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E7D78E56AE03572.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e7d78e56ae03572(regime);
                    bencher.iter(|| reference_7e7d78e56ae03572(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_895C004D562E4ECF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_895c004d562e4ecf(regime);
                    bencher.iter(|| native_895c004d562e4ecf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_895C004D562E4ECF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_895c004d562e4ecf(regime);
                    bencher.iter(|| rust_895c004d562e4ecf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_895C004D562E4ECF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_895c004d562e4ecf(regime);
                    bencher.iter(|| reference_895c004d562e4ecf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B5A93EC33069F1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b5a93ec33069f1f(regime);
                    bencher.iter(|| native_8b5a93ec33069f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B5A93EC33069F1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b5a93ec33069f1f(regime);
                    bencher.iter(|| rust_8b5a93ec33069f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B5A93EC33069F1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b5a93ec33069f1f(regime);
                    bencher.iter(|| reference_8b5a93ec33069f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E6CCD270D0B3F3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e6ccd270d0b3f3b(regime);
                    bencher.iter(|| native_8e6ccd270d0b3f3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E6CCD270D0B3F3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e6ccd270d0b3f3b(regime);
                    bencher.iter(|| rust_8e6ccd270d0b3f3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E6CCD270D0B3F3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e6ccd270d0b3f3b(regime);
                    bencher.iter(|| reference_8e6ccd270d0b3f3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93A16CF7A8465B2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93a16cf7a8465b2f(regime);
                    bencher.iter(|| native_93a16cf7a8465b2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93A16CF7A8465B2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93a16cf7a8465b2f(regime);
                    bencher.iter(|| rust_93a16cf7a8465b2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93A16CF7A8465B2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93a16cf7a8465b2f(regime);
                    bencher.iter(|| reference_93a16cf7a8465b2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9822A9F85A038B63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9822a9f85a038b63(regime);
                    bencher.iter(|| native_9822a9f85a038b63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9822A9F85A038B63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9822a9f85a038b63(regime);
                    bencher.iter(|| rust_9822a9f85a038b63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9822A9F85A038B63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9822a9f85a038b63(regime);
                    bencher.iter(|| reference_9822a9f85a038b63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98E8FD2333696734.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98e8fd2333696734(regime);
                    bencher.iter(|| native_98e8fd2333696734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98E8FD2333696734.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98e8fd2333696734(regime);
                    bencher.iter(|| rust_98e8fd2333696734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98E8FD2333696734.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98e8fd2333696734(regime);
                    bencher.iter(|| reference_98e8fd2333696734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1F54B033E718BE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1f54b033e718be0(regime);
                    bencher.iter(|| native_a1f54b033e718be0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1F54B033E718BE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1f54b033e718be0(regime);
                    bencher.iter(|| rust_a1f54b033e718be0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1F54B033E718BE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1f54b033e718be0(regime);
                    bencher.iter(|| reference_a1f54b033e718be0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2ED31A9C65972B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2ed31a9c65972b1(regime);
                    bencher.iter(|| native_a2ed31a9c65972b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2ED31A9C65972B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2ed31a9c65972b1(regime);
                    bencher.iter(|| rust_a2ed31a9c65972b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2ED31A9C65972B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2ed31a9c65972b1(regime);
                    bencher.iter(|| reference_a2ed31a9c65972b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A669ED44E54ACCA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a669ed44e54acca8(regime);
                    bencher.iter(|| native_a669ed44e54acca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A669ED44E54ACCA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a669ed44e54acca8(regime);
                    bencher.iter(|| rust_a669ed44e54acca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A669ED44E54ACCA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a669ed44e54acca8(regime);
                    bencher.iter(|| reference_a669ed44e54acca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9A4D08E88E30342.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9a4d08e88e30342(regime);
                    bencher.iter(|| native_a9a4d08e88e30342(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9A4D08E88E30342.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9a4d08e88e30342(regime);
                    bencher.iter(|| rust_a9a4d08e88e30342(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9A4D08E88E30342.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9a4d08e88e30342(regime);
                    bencher.iter(|| reference_a9a4d08e88e30342(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B707F1C1A386CB33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b707f1c1a386cb33(regime);
                    bencher.iter(|| native_b707f1c1a386cb33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B707F1C1A386CB33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b707f1c1a386cb33(regime);
                    bencher.iter(|| rust_b707f1c1a386cb33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B707F1C1A386CB33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b707f1c1a386cb33(regime);
                    bencher.iter(|| reference_b707f1c1a386cb33(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_09158C6E915CCDD4 , RUST_09158C6E915CCDD4 , REFERENCE_09158C6E915CCDD4 , NATIVE_18CA582553E8B109 , RUST_18CA582553E8B109 , REFERENCE_18CA582553E8B109 , NATIVE_1B0A869F019D0A34 , RUST_1B0A869F019D0A34 , REFERENCE_1B0A869F019D0A34 , NATIVE_1C897CB6044CAA8B , RUST_1C897CB6044CAA8B , REFERENCE_1C897CB6044CAA8B , NATIVE_1FE954F7CD3BF4C6 , RUST_1FE954F7CD3BF4C6 , REFERENCE_1FE954F7CD3BF4C6 , NATIVE_23502B7B8FEF87C5 , RUST_23502B7B8FEF87C5 , REFERENCE_23502B7B8FEF87C5 , NATIVE_2E0EB6BE3D822F02 , RUST_2E0EB6BE3D822F02 , REFERENCE_2E0EB6BE3D822F02 , NATIVE_3911CB3DEB024581 , RUST_3911CB3DEB024581 , REFERENCE_3911CB3DEB024581 , NATIVE_40276C31DB456E45 , RUST_40276C31DB456E45 , REFERENCE_40276C31DB456E45 , NATIVE_4618B2AAF193836B , RUST_4618B2AAF193836B , REFERENCE_4618B2AAF193836B , NATIVE_47192FEA0C3C08A4 , RUST_47192FEA0C3C08A4 , REFERENCE_47192FEA0C3C08A4 , NATIVE_4A5F6BE063609818 , RUST_4A5F6BE063609818 , REFERENCE_4A5F6BE063609818 , NATIVE_4BCB39919AAC2474 , RUST_4BCB39919AAC2474 , REFERENCE_4BCB39919AAC2474 , NATIVE_584D865C220E65EA , RUST_584D865C220E65EA , REFERENCE_584D865C220E65EA , NATIVE_5B03ADCE6D15C926 , RUST_5B03ADCE6D15C926 , REFERENCE_5B03ADCE6D15C926 , NATIVE_61A44F8C28C17833 , RUST_61A44F8C28C17833 , REFERENCE_61A44F8C28C17833 , NATIVE_640ED27BBBA3960A , RUST_640ED27BBBA3960A , REFERENCE_640ED27BBBA3960A , NATIVE_66CC1B9BAE33706B , RUST_66CC1B9BAE33706B , REFERENCE_66CC1B9BAE33706B , NATIVE_71AEC6A592F7016C , RUST_71AEC6A592F7016C , REFERENCE_71AEC6A592F7016C , NATIVE_78F834D937324295 , RUST_78F834D937324295 , REFERENCE_78F834D937324295 , NATIVE_7E7D78E56AE03572 , RUST_7E7D78E56AE03572 , REFERENCE_7E7D78E56AE03572 , NATIVE_895C004D562E4ECF , RUST_895C004D562E4ECF , REFERENCE_895C004D562E4ECF , NATIVE_8B5A93EC33069F1F , RUST_8B5A93EC33069F1F , REFERENCE_8B5A93EC33069F1F , NATIVE_8E6CCD270D0B3F3B , RUST_8E6CCD270D0B3F3B , REFERENCE_8E6CCD270D0B3F3B , NATIVE_93A16CF7A8465B2F , RUST_93A16CF7A8465B2F , REFERENCE_93A16CF7A8465B2F , NATIVE_9822A9F85A038B63 , RUST_9822A9F85A038B63 , REFERENCE_9822A9F85A038B63 , NATIVE_98E8FD2333696734 , RUST_98E8FD2333696734 , REFERENCE_98E8FD2333696734 , NATIVE_A1F54B033E718BE0 , RUST_A1F54B033E718BE0 , REFERENCE_A1F54B033E718BE0 , NATIVE_A2ED31A9C65972B1 , RUST_A2ED31A9C65972B1 , REFERENCE_A2ED31A9C65972B1 , NATIVE_A669ED44E54ACCA8 , RUST_A669ED44E54ACCA8 , REFERENCE_A669ED44E54ACCA8 , NATIVE_A9A4D08E88E30342 , RUST_A9A4D08E88E30342 , REFERENCE_A9A4D08E88E30342 , NATIVE_B707F1C1A386CB33 , RUST_B707F1C1A386CB33 , REFERENCE_B707F1C1A386CB33] , } , } ,);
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
