//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_capture_ascii_005";
regexity::regex!(Native0, "(f)inspyv4", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(f)inspyv4", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(f)inspyv2", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(f)inspyv2", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(C)onnected", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(C)onnected", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(J)ane Dow\\'s x64 machine", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(J)ane Dow\\'s x64 machine", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(w)114o00000000\\.dat", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(w)114o00000000\\.dat", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(D)DOSUDPFLOOD", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(D)DOSUDPFLOOD", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(D)eleteSubKey", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(D)eleteSubKey", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(J)ane Dow\\'s x32 machine", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(J)ane Dow\\'s x32 machine", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(X)TREMEUPDATE", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(X)TREMEUPDATE", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(D)DOSHTTPFLOOD", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(D)DOSHTTPFLOOD", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(m)odSqueezer", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(m)odSqueezer", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(X)tremeKeylogger", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(X)tremeKeylogger", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(m)odSniff", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(m)odSniff", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(Series60)/5\\.0", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(Series60)/5\\.0", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(n)etsh firewall", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(n)etsh firewall", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(U)nitGetServer", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(U)nitGetServer", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(Android) Donut", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(Android) Donut", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(S)hadowTech Rat\\.exe", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(S)hadowTech Rat\\.exe", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(B)ase64String", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(B)ase64String", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(t)111o00000000\\.dat", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(t)111o00000000\\.dat", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(m)odSocketMaster", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(m)odSocketMaster", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(S)ystem\\\\CurrentControlSet\\\\Services\\\\mssounddx",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(S)ystem\\\\CurrentControlSet\\\\Services\\\\mssounddx",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(#)BOT#CloseServer", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(#)BOT#CloseServer", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(m)odInjPE", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(m)odInjPE", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(N)AME,EMAIL CLIENT,EMAIL ADDRESS,SERVER NAME,SERVER TYPE,USERNAME,PASSWORD,PROFILE",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(N)AME,EMAIL CLIENT,EMAIL ADDRESS,SERVER NAME,SERVER TYPE,USERNAME,PASSWORD,PROFILE",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(t)mrInfoTO", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(t)mrInfoTO", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(S)hadowTech_Rat", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(S)hadowTech_Rat", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(X)tremeRAT", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(X)tremeRAT", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(m)odAPI", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(m)odAPI", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(c)md\\.exe \\/c ping 127\\.0\\.0\\.1 & del",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(c)md\\.exe \\/c ping 127\\.0\\.0\\.1 & del",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(E)ngine started", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(E)ngine started", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(I)\\'m going to start the program",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(I)\\'m going to start the program", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3053usize,
        id: "cd2e944223079e43",
        pattern: "(f)inspyv4",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 3052usize,
        id: "cd2e9a422307a875",
        pattern: "(f)inspyv2",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 1860usize,
        id: "cddb7c717dea64f5",
        pattern: "(C)onnected",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Njrat.yar",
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
        index: 1992usize,
        id: "cf0672a8db60ef0b",
        pattern: "(J)ane Dow\\'s x64 machine",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 3237usize,
        id: "d558ca25cbce571f",
        pattern: "(w)114o00000000\\.dat",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 1909usize,
        id: "d5922a8a3eb4faa3",
        pattern: "(D)DOSUDPFLOOD",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 1910usize,
        id: "d5ea2c84d9dbfdfa",
        pattern: "(D)eleteSubKey",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Njrat.yar",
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
        index: 1991usize,
        id: "d623dc46a7b5a2dc",
        pattern: "(J)ane Dow\\'s x32 machine",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 2263usize,
        id: "d823ec038178e3b2",
        pattern: "(X)TREMEUPDATE",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Xtreme.yar",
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
        index: 1907usize,
        id: "da6fe86f7745d1aa",
        pattern: "(D)DOSHTTPFLOOD",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 3141usize,
        id: "dc99fcbf55fd63a4",
        pattern: "(m)odSqueezer",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 2264usize,
        id: "dd3efe783d169fd6",
        pattern: "(X)tremeKeylogger",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Xtreme.yar",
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
        index: 3138usize,
        id: "dd43cd4e80d7dd92",
        pattern: "(m)odSniff",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 2159usize,
        id: "e0c9e0e244071e5b",
        pattern: "(Series60)/5\\.0",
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
        index: 3152usize,
        id: "e13a8179793edfac",
        pattern: "(n)etsh firewall",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Njrat.yar",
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
        index: 2211usize,
        id: "e380186e444ead13",
        pattern: "(U)nitGetServer",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Xtreme.yar",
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
        index: 1821usize,
        id: "e440109fb693da25",
        pattern: "(Android) Donut",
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
        index: 2140usize,
        id: "e4d33cb1fd6c50a1",
        pattern: "(S)hadowTech Rat\\.exe",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_ShadowTech.yar",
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
        index: 1842usize,
        id: "e5c8dc7017ca30e6",
        pattern: "(B)ase64String",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Njrat.yar",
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
        index: 3194usize,
        id: "e6ca16c7a09e60f1",
        pattern: "(t)111o00000000\\.dat",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 3139usize,
        id: "e9020e00a500f935",
        pattern: "(m)odSocketMaster",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 2142usize,
        id: "eab68730c637e072",
        pattern: "(S)ystem\\\\CurrentControlSet\\\\Services\\\\mssounddx",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 507usize,
        id: "ec91b3049d27c3d0",
        pattern: "(#)BOT#CloseServer",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 3131usize,
        id: "ecc7f7b3e540f672",
        pattern: "(m)odInjPE",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 2036usize,
        id: "ed769766520fbf85",
        pattern: "(N)AME,EMAIL CLIENT,EMAIL ADDRESS,SERVER NAME,SERVER TYPE,USERNAME,PASSWORD,PROFILE",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 3208usize,
        id: "ef986802a47fb116",
        pattern: "(t)mrInfoTO",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 2141usize,
        id: "f187d7f7be14c22a",
        pattern: "(S)hadowTech_Rat",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_ShadowTech.yar",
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
        index: 2265usize,
        id: "f25e44dea6b77f86",
        pattern: "(X)tremeRAT",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Xtreme.yar",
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
        index: 3122usize,
        id: "f72af39138d7e05a",
        pattern: "(m)odAPI",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 3019usize,
        id: "fa4721d2f5472b8c",
        pattern: "(c)md\\.exe \\/c ping 127\\.0\\.0\\.1 & del",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Njrat.yar",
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
        index: 1919usize,
        id: "fc26ed1a39950e2d",
        pattern: "(E)ngine started",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 1984usize,
        id: "fdf09afb5c7c535d",
        pattern: "(I)\\'m going to start the program",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
    fn setup_rust_cd2e944223079e43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD2E944223079E43,
        GROUP_NAME,
        "count_rust_f_inspyv4_cd2e944223079e43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd2e944223079e43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd2e944223079e43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd2e944223079e43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd2e944223079e43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd2e944223079e43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd2e944223079e43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd2e944223079e43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd2e944223079e43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd2e944223079e43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd2e944223079e43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd2e944223079e43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd2e944223079e43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd2e944223079e43)]
    fn rust_cd2e944223079e43(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd2e944223079e43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd2e944223079e43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD2E944223079E43,
        GROUP_NAME,
        "count_rust_f_inspyv4_cd2e944223079e43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd2e944223079e43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd2e944223079e43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd2e944223079e43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd2e944223079e43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd2e944223079e43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd2e944223079e43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd2e944223079e43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd2e944223079e43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd2e944223079e43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd2e944223079e43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd2e944223079e43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd2e944223079e43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd2e944223079e43)]
    fn reference_cd2e944223079e43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd2e944223079e43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd2e9a422307a875(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD2E9A422307A875,
        GROUP_NAME,
        "count_rust_f_inspyv2_cd2e9a422307a875"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd2e9a422307a875)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd2e9a422307a875)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd2e9a422307a875)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd2e9a422307a875)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd2e9a422307a875)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd2e9a422307a875)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd2e9a422307a875)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd2e9a422307a875)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd2e9a422307a875)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd2e9a422307a875)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd2e9a422307a875)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd2e9a422307a875)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd2e9a422307a875)]
    fn rust_cd2e9a422307a875(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd2e9a422307a875"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd2e9a422307a875(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD2E9A422307A875,
        GROUP_NAME,
        "count_rust_f_inspyv2_cd2e9a422307a875"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd2e9a422307a875)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd2e9a422307a875)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd2e9a422307a875)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd2e9a422307a875)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd2e9a422307a875)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd2e9a422307a875)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd2e9a422307a875)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd2e9a422307a875)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd2e9a422307a875)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd2e9a422307a875)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd2e9a422307a875)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd2e9a422307a875)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd2e9a422307a875)]
    fn reference_cd2e9a422307a875(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd2e9a422307a875"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cddb7c717dea64f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDDB7C717DEA64F5,
        GROUP_NAME,
        "count_rust_c_onnected_cddb7c717dea64f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cddb7c717dea64f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cddb7c717dea64f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cddb7c717dea64f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cddb7c717dea64f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cddb7c717dea64f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cddb7c717dea64f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cddb7c717dea64f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cddb7c717dea64f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cddb7c717dea64f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cddb7c717dea64f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cddb7c717dea64f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cddb7c717dea64f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cddb7c717dea64f5)]
    fn rust_cddb7c717dea64f5(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cddb7c717dea64f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cddb7c717dea64f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDDB7C717DEA64F5,
        GROUP_NAME,
        "count_rust_c_onnected_cddb7c717dea64f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cddb7c717dea64f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cddb7c717dea64f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cddb7c717dea64f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cddb7c717dea64f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cddb7c717dea64f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cddb7c717dea64f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cddb7c717dea64f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cddb7c717dea64f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cddb7c717dea64f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cddb7c717dea64f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cddb7c717dea64f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cddb7c717dea64f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cddb7c717dea64f5)]
    fn reference_cddb7c717dea64f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cddb7c717dea64f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf0672a8db60ef0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF0672A8DB60EF0B,
        GROUP_NAME,
        "count_rust_j_ane_dow_s_cf0672a8db60ef0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf0672a8db60ef0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf0672a8db60ef0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf0672a8db60ef0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf0672a8db60ef0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf0672a8db60ef0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf0672a8db60ef0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf0672a8db60ef0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf0672a8db60ef0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf0672a8db60ef0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf0672a8db60ef0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf0672a8db60ef0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf0672a8db60ef0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf0672a8db60ef0b)]
    fn rust_cf0672a8db60ef0b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf0672a8db60ef0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf0672a8db60ef0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF0672A8DB60EF0B,
        GROUP_NAME,
        "count_rust_j_ane_dow_s_cf0672a8db60ef0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf0672a8db60ef0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf0672a8db60ef0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf0672a8db60ef0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf0672a8db60ef0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf0672a8db60ef0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf0672a8db60ef0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf0672a8db60ef0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf0672a8db60ef0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf0672a8db60ef0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf0672a8db60ef0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf0672a8db60ef0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf0672a8db60ef0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf0672a8db60ef0b)]
    fn reference_cf0672a8db60ef0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf0672a8db60ef0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d558ca25cbce571f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D558CA25CBCE571F,
        GROUP_NAME,
        "count_rust_w_114o00000000_dat_d558ca25cbce571f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d558ca25cbce571f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d558ca25cbce571f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d558ca25cbce571f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d558ca25cbce571f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d558ca25cbce571f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d558ca25cbce571f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d558ca25cbce571f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d558ca25cbce571f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d558ca25cbce571f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d558ca25cbce571f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d558ca25cbce571f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d558ca25cbce571f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d558ca25cbce571f)]
    fn rust_d558ca25cbce571f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d558ca25cbce571f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d558ca25cbce571f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D558CA25CBCE571F,
        GROUP_NAME,
        "count_rust_w_114o00000000_dat_d558ca25cbce571f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d558ca25cbce571f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d558ca25cbce571f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d558ca25cbce571f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d558ca25cbce571f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d558ca25cbce571f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d558ca25cbce571f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d558ca25cbce571f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d558ca25cbce571f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d558ca25cbce571f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d558ca25cbce571f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d558ca25cbce571f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d558ca25cbce571f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d558ca25cbce571f)]
    fn reference_d558ca25cbce571f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d558ca25cbce571f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5922a8a3eb4faa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5922A8A3EB4FAA3,
        GROUP_NAME,
        "count_rust_d_dosudpflood_d5922a8a3eb4faa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5922a8a3eb4faa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5922a8a3eb4faa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5922a8a3eb4faa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5922a8a3eb4faa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5922a8a3eb4faa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5922a8a3eb4faa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5922a8a3eb4faa3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5922a8a3eb4faa3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5922a8a3eb4faa3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5922a8a3eb4faa3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5922a8a3eb4faa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5922a8a3eb4faa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5922a8a3eb4faa3)]
    fn rust_d5922a8a3eb4faa3(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5922a8a3eb4faa3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5922a8a3eb4faa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5922A8A3EB4FAA3,
        GROUP_NAME,
        "count_rust_d_dosudpflood_d5922a8a3eb4faa3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5922a8a3eb4faa3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5922a8a3eb4faa3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5922a8a3eb4faa3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5922a8a3eb4faa3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5922a8a3eb4faa3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5922a8a3eb4faa3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5922a8a3eb4faa3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5922a8a3eb4faa3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5922a8a3eb4faa3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5922a8a3eb4faa3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5922a8a3eb4faa3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5922a8a3eb4faa3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5922a8a3eb4faa3)]
    fn reference_d5922a8a3eb4faa3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5922a8a3eb4faa3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5ea2c84d9dbfdfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5EA2C84D9DBFDFA,
        GROUP_NAME,
        "count_rust_d_eletesubkey_d5ea2c84d9dbfdfa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5ea2c84d9dbfdfa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5ea2c84d9dbfdfa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5ea2c84d9dbfdfa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5ea2c84d9dbfdfa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5ea2c84d9dbfdfa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5ea2c84d9dbfdfa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5ea2c84d9dbfdfa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5ea2c84d9dbfdfa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5ea2c84d9dbfdfa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5ea2c84d9dbfdfa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5ea2c84d9dbfdfa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5ea2c84d9dbfdfa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5ea2c84d9dbfdfa)]
    fn rust_d5ea2c84d9dbfdfa(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5ea2c84d9dbfdfa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5ea2c84d9dbfdfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5EA2C84D9DBFDFA,
        GROUP_NAME,
        "count_rust_d_eletesubkey_d5ea2c84d9dbfdfa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5ea2c84d9dbfdfa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5ea2c84d9dbfdfa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5ea2c84d9dbfdfa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5ea2c84d9dbfdfa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5ea2c84d9dbfdfa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5ea2c84d9dbfdfa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5ea2c84d9dbfdfa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5ea2c84d9dbfdfa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5ea2c84d9dbfdfa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5ea2c84d9dbfdfa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5ea2c84d9dbfdfa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5ea2c84d9dbfdfa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5ea2c84d9dbfdfa)]
    fn reference_d5ea2c84d9dbfdfa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5ea2c84d9dbfdfa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d623dc46a7b5a2dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D623DC46A7B5A2DC,
        GROUP_NAME,
        "count_rust_j_ane_dow_s_d623dc46a7b5a2dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d623dc46a7b5a2dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d623dc46a7b5a2dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d623dc46a7b5a2dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d623dc46a7b5a2dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d623dc46a7b5a2dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d623dc46a7b5a2dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d623dc46a7b5a2dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d623dc46a7b5a2dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d623dc46a7b5a2dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d623dc46a7b5a2dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d623dc46a7b5a2dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d623dc46a7b5a2dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d623dc46a7b5a2dc)]
    fn rust_d623dc46a7b5a2dc(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d623dc46a7b5a2dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d623dc46a7b5a2dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D623DC46A7B5A2DC,
        GROUP_NAME,
        "count_rust_j_ane_dow_s_d623dc46a7b5a2dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d623dc46a7b5a2dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d623dc46a7b5a2dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d623dc46a7b5a2dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d623dc46a7b5a2dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d623dc46a7b5a2dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d623dc46a7b5a2dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d623dc46a7b5a2dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d623dc46a7b5a2dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d623dc46a7b5a2dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d623dc46a7b5a2dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d623dc46a7b5a2dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d623dc46a7b5a2dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d623dc46a7b5a2dc)]
    fn reference_d623dc46a7b5a2dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d623dc46a7b5a2dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d823ec038178e3b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D823EC038178E3B2,
        GROUP_NAME,
        "count_rust_x_tremeupdate_d823ec038178e3b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d823ec038178e3b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d823ec038178e3b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d823ec038178e3b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d823ec038178e3b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d823ec038178e3b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d823ec038178e3b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d823ec038178e3b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d823ec038178e3b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d823ec038178e3b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d823ec038178e3b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d823ec038178e3b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d823ec038178e3b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d823ec038178e3b2)]
    fn rust_d823ec038178e3b2(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d823ec038178e3b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d823ec038178e3b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D823EC038178E3B2,
        GROUP_NAME,
        "count_rust_x_tremeupdate_d823ec038178e3b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d823ec038178e3b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d823ec038178e3b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d823ec038178e3b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d823ec038178e3b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d823ec038178e3b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d823ec038178e3b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d823ec038178e3b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d823ec038178e3b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d823ec038178e3b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d823ec038178e3b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d823ec038178e3b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d823ec038178e3b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d823ec038178e3b2)]
    fn reference_d823ec038178e3b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d823ec038178e3b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da6fe86f7745d1aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA6FE86F7745D1AA,
        GROUP_NAME,
        "count_rust_d_doshttpflood_da6fe86f7745d1aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da6fe86f7745d1aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da6fe86f7745d1aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da6fe86f7745d1aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da6fe86f7745d1aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da6fe86f7745d1aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da6fe86f7745d1aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da6fe86f7745d1aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da6fe86f7745d1aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da6fe86f7745d1aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da6fe86f7745d1aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da6fe86f7745d1aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da6fe86f7745d1aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da6fe86f7745d1aa)]
    fn rust_da6fe86f7745d1aa(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da6fe86f7745d1aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da6fe86f7745d1aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA6FE86F7745D1AA,
        GROUP_NAME,
        "count_rust_d_doshttpflood_da6fe86f7745d1aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da6fe86f7745d1aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da6fe86f7745d1aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da6fe86f7745d1aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da6fe86f7745d1aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da6fe86f7745d1aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da6fe86f7745d1aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da6fe86f7745d1aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da6fe86f7745d1aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da6fe86f7745d1aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da6fe86f7745d1aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da6fe86f7745d1aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da6fe86f7745d1aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da6fe86f7745d1aa)]
    fn reference_da6fe86f7745d1aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da6fe86f7745d1aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc99fcbf55fd63a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC99FCBF55FD63A4,
        GROUP_NAME,
        "count_rust_m_odsqueezer_dc99fcbf55fd63a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc99fcbf55fd63a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc99fcbf55fd63a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc99fcbf55fd63a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc99fcbf55fd63a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc99fcbf55fd63a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc99fcbf55fd63a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc99fcbf55fd63a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc99fcbf55fd63a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc99fcbf55fd63a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc99fcbf55fd63a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc99fcbf55fd63a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc99fcbf55fd63a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc99fcbf55fd63a4)]
    fn rust_dc99fcbf55fd63a4(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc99fcbf55fd63a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc99fcbf55fd63a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC99FCBF55FD63A4,
        GROUP_NAME,
        "count_rust_m_odsqueezer_dc99fcbf55fd63a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc99fcbf55fd63a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc99fcbf55fd63a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc99fcbf55fd63a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc99fcbf55fd63a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc99fcbf55fd63a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc99fcbf55fd63a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc99fcbf55fd63a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc99fcbf55fd63a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc99fcbf55fd63a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc99fcbf55fd63a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc99fcbf55fd63a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc99fcbf55fd63a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc99fcbf55fd63a4)]
    fn reference_dc99fcbf55fd63a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc99fcbf55fd63a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd3efe783d169fd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD3EFE783D169FD6,
        GROUP_NAME,
        "count_rust_x_tremekeylogger_dd3efe783d169fd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd3efe783d169fd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd3efe783d169fd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd3efe783d169fd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd3efe783d169fd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd3efe783d169fd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd3efe783d169fd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd3efe783d169fd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd3efe783d169fd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd3efe783d169fd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd3efe783d169fd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd3efe783d169fd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd3efe783d169fd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd3efe783d169fd6)]
    fn rust_dd3efe783d169fd6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd3efe783d169fd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd3efe783d169fd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD3EFE783D169FD6,
        GROUP_NAME,
        "count_rust_x_tremekeylogger_dd3efe783d169fd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd3efe783d169fd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd3efe783d169fd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd3efe783d169fd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd3efe783d169fd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd3efe783d169fd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd3efe783d169fd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd3efe783d169fd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd3efe783d169fd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd3efe783d169fd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd3efe783d169fd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd3efe783d169fd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd3efe783d169fd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd3efe783d169fd6)]
    fn reference_dd3efe783d169fd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd3efe783d169fd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd43cd4e80d7dd92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD43CD4E80D7DD92,
        GROUP_NAME,
        "count_rust_m_odsniff_dd43cd4e80d7dd92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd43cd4e80d7dd92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd43cd4e80d7dd92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd43cd4e80d7dd92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd43cd4e80d7dd92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd43cd4e80d7dd92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd43cd4e80d7dd92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd43cd4e80d7dd92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd43cd4e80d7dd92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd43cd4e80d7dd92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd43cd4e80d7dd92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd43cd4e80d7dd92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd43cd4e80d7dd92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd43cd4e80d7dd92)]
    fn rust_dd43cd4e80d7dd92(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd43cd4e80d7dd92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd43cd4e80d7dd92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD43CD4E80D7DD92,
        GROUP_NAME,
        "count_rust_m_odsniff_dd43cd4e80d7dd92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd43cd4e80d7dd92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd43cd4e80d7dd92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd43cd4e80d7dd92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd43cd4e80d7dd92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd43cd4e80d7dd92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd43cd4e80d7dd92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd43cd4e80d7dd92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd43cd4e80d7dd92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd43cd4e80d7dd92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd43cd4e80d7dd92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd43cd4e80d7dd92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd43cd4e80d7dd92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd43cd4e80d7dd92)]
    fn reference_dd43cd4e80d7dd92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd43cd4e80d7dd92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0c9e0e244071e5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0C9E0E244071E5B,
        GROUP_NAME,
        "count_rust_series60_5_0_e0c9e0e244071e5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0c9e0e244071e5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0c9e0e244071e5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0c9e0e244071e5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0c9e0e244071e5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0c9e0e244071e5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0c9e0e244071e5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0c9e0e244071e5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0c9e0e244071e5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0c9e0e244071e5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0c9e0e244071e5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0c9e0e244071e5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0c9e0e244071e5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0c9e0e244071e5b)]
    fn rust_e0c9e0e244071e5b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0c9e0e244071e5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0c9e0e244071e5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0C9E0E244071E5B,
        GROUP_NAME,
        "count_rust_series60_5_0_e0c9e0e244071e5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0c9e0e244071e5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0c9e0e244071e5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0c9e0e244071e5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0c9e0e244071e5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0c9e0e244071e5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0c9e0e244071e5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0c9e0e244071e5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0c9e0e244071e5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0c9e0e244071e5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0c9e0e244071e5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0c9e0e244071e5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0c9e0e244071e5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0c9e0e244071e5b)]
    fn reference_e0c9e0e244071e5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0c9e0e244071e5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e13a8179793edfac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E13A8179793EDFAC,
        GROUP_NAME,
        "count_rust_n_etsh_firewall_e13a8179793edfac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e13a8179793edfac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e13a8179793edfac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e13a8179793edfac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e13a8179793edfac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e13a8179793edfac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e13a8179793edfac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e13a8179793edfac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e13a8179793edfac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e13a8179793edfac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e13a8179793edfac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e13a8179793edfac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e13a8179793edfac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e13a8179793edfac)]
    fn rust_e13a8179793edfac(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e13a8179793edfac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e13a8179793edfac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E13A8179793EDFAC,
        GROUP_NAME,
        "count_rust_n_etsh_firewall_e13a8179793edfac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e13a8179793edfac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e13a8179793edfac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e13a8179793edfac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e13a8179793edfac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e13a8179793edfac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e13a8179793edfac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e13a8179793edfac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e13a8179793edfac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e13a8179793edfac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e13a8179793edfac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e13a8179793edfac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e13a8179793edfac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e13a8179793edfac)]
    fn reference_e13a8179793edfac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e13a8179793edfac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e380186e444ead13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E380186E444EAD13,
        GROUP_NAME,
        "count_rust_u_nitgetserver_e380186e444ead13"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e380186e444ead13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e380186e444ead13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e380186e444ead13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e380186e444ead13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e380186e444ead13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e380186e444ead13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e380186e444ead13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e380186e444ead13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e380186e444ead13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e380186e444ead13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e380186e444ead13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e380186e444ead13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e380186e444ead13)]
    fn rust_e380186e444ead13(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e380186e444ead13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e380186e444ead13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E380186E444EAD13,
        GROUP_NAME,
        "count_rust_u_nitgetserver_e380186e444ead13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e380186e444ead13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e380186e444ead13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e380186e444ead13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e380186e444ead13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e380186e444ead13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e380186e444ead13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e380186e444ead13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e380186e444ead13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e380186e444ead13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e380186e444ead13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e380186e444ead13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e380186e444ead13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e380186e444ead13)]
    fn reference_e380186e444ead13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e380186e444ead13"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e440109fb693da25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E440109FB693DA25,
        GROUP_NAME,
        "count_rust_android_donut_e440109fb693da25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e440109fb693da25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e440109fb693da25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e440109fb693da25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e440109fb693da25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e440109fb693da25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e440109fb693da25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e440109fb693da25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e440109fb693da25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e440109fb693da25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e440109fb693da25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e440109fb693da25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e440109fb693da25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e440109fb693da25)]
    fn rust_e440109fb693da25(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e440109fb693da25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e440109fb693da25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E440109FB693DA25,
        GROUP_NAME,
        "count_rust_android_donut_e440109fb693da25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e440109fb693da25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e440109fb693da25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e440109fb693da25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e440109fb693da25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e440109fb693da25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e440109fb693da25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e440109fb693da25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e440109fb693da25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e440109fb693da25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e440109fb693da25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e440109fb693da25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e440109fb693da25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e440109fb693da25)]
    fn reference_e440109fb693da25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e440109fb693da25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4d33cb1fd6c50a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4D33CB1FD6C50A1,
        GROUP_NAME,
        "count_rust_s_hadowtech_rat_exe_e4d33cb1fd6c50a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4d33cb1fd6c50a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4d33cb1fd6c50a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4d33cb1fd6c50a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4d33cb1fd6c50a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4d33cb1fd6c50a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4d33cb1fd6c50a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4d33cb1fd6c50a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4d33cb1fd6c50a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4d33cb1fd6c50a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4d33cb1fd6c50a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4d33cb1fd6c50a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4d33cb1fd6c50a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4d33cb1fd6c50a1)]
    fn rust_e4d33cb1fd6c50a1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4d33cb1fd6c50a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4d33cb1fd6c50a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4D33CB1FD6C50A1,
        GROUP_NAME,
        "count_rust_s_hadowtech_rat_exe_e4d33cb1fd6c50a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4d33cb1fd6c50a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4d33cb1fd6c50a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4d33cb1fd6c50a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4d33cb1fd6c50a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4d33cb1fd6c50a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4d33cb1fd6c50a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4d33cb1fd6c50a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4d33cb1fd6c50a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4d33cb1fd6c50a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4d33cb1fd6c50a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4d33cb1fd6c50a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4d33cb1fd6c50a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4d33cb1fd6c50a1)]
    fn reference_e4d33cb1fd6c50a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4d33cb1fd6c50a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5c8dc7017ca30e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5C8DC7017CA30E6,
        GROUP_NAME,
        "count_rust_b_ase64string_e5c8dc7017ca30e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5c8dc7017ca30e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5c8dc7017ca30e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5c8dc7017ca30e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5c8dc7017ca30e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5c8dc7017ca30e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5c8dc7017ca30e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5c8dc7017ca30e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5c8dc7017ca30e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5c8dc7017ca30e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5c8dc7017ca30e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5c8dc7017ca30e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5c8dc7017ca30e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5c8dc7017ca30e6)]
    fn rust_e5c8dc7017ca30e6(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5c8dc7017ca30e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5c8dc7017ca30e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5C8DC7017CA30E6,
        GROUP_NAME,
        "count_rust_b_ase64string_e5c8dc7017ca30e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5c8dc7017ca30e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5c8dc7017ca30e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5c8dc7017ca30e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5c8dc7017ca30e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5c8dc7017ca30e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5c8dc7017ca30e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5c8dc7017ca30e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5c8dc7017ca30e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5c8dc7017ca30e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5c8dc7017ca30e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5c8dc7017ca30e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5c8dc7017ca30e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5c8dc7017ca30e6)]
    fn reference_e5c8dc7017ca30e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5c8dc7017ca30e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6ca16c7a09e60f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6CA16C7A09E60F1,
        GROUP_NAME,
        "count_rust_t_111o00000000_dat_e6ca16c7a09e60f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6ca16c7a09e60f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6ca16c7a09e60f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6ca16c7a09e60f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6ca16c7a09e60f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6ca16c7a09e60f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6ca16c7a09e60f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6ca16c7a09e60f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6ca16c7a09e60f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6ca16c7a09e60f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6ca16c7a09e60f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6ca16c7a09e60f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6ca16c7a09e60f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6ca16c7a09e60f1)]
    fn rust_e6ca16c7a09e60f1(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6ca16c7a09e60f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6ca16c7a09e60f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6CA16C7A09E60F1,
        GROUP_NAME,
        "count_rust_t_111o00000000_dat_e6ca16c7a09e60f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6ca16c7a09e60f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6ca16c7a09e60f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6ca16c7a09e60f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6ca16c7a09e60f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6ca16c7a09e60f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6ca16c7a09e60f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6ca16c7a09e60f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6ca16c7a09e60f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6ca16c7a09e60f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6ca16c7a09e60f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6ca16c7a09e60f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6ca16c7a09e60f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6ca16c7a09e60f1)]
    fn reference_e6ca16c7a09e60f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6ca16c7a09e60f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9020e00a500f935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9020E00A500F935,
        GROUP_NAME,
        "count_rust_m_odsocketmaster_e9020e00a500f935"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9020e00a500f935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9020e00a500f935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9020e00a500f935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9020e00a500f935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9020e00a500f935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9020e00a500f935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9020e00a500f935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9020e00a500f935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9020e00a500f935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9020e00a500f935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9020e00a500f935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9020e00a500f935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9020e00a500f935)]
    fn rust_e9020e00a500f935(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9020e00a500f935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9020e00a500f935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9020E00A500F935,
        GROUP_NAME,
        "count_rust_m_odsocketmaster_e9020e00a500f935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9020e00a500f935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9020e00a500f935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9020e00a500f935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9020e00a500f935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9020e00a500f935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9020e00a500f935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9020e00a500f935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9020e00a500f935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9020e00a500f935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9020e00a500f935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9020e00a500f935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9020e00a500f935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9020e00a500f935)]
    fn reference_e9020e00a500f935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9020e00a500f935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eab68730c637e072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAB68730C637E072,
        GROUP_NAME,
        "count_rust_s_ystem_currentcontrolset_se_eab68730c637e072"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eab68730c637e072)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eab68730c637e072)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eab68730c637e072)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eab68730c637e072)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eab68730c637e072)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eab68730c637e072)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eab68730c637e072)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eab68730c637e072)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eab68730c637e072)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eab68730c637e072)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eab68730c637e072)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eab68730c637e072)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eab68730c637e072)]
    fn rust_eab68730c637e072(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eab68730c637e072"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eab68730c637e072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAB68730C637E072,
        GROUP_NAME,
        "count_rust_s_ystem_currentcontrolset_se_eab68730c637e072"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eab68730c637e072)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eab68730c637e072)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eab68730c637e072)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eab68730c637e072)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eab68730c637e072)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eab68730c637e072)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eab68730c637e072)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eab68730c637e072)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eab68730c637e072)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eab68730c637e072)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eab68730c637e072)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eab68730c637e072)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eab68730c637e072)]
    fn reference_eab68730c637e072(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eab68730c637e072"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec91b3049d27c3d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC91B3049D27C3D0,
        GROUP_NAME,
        "count_rust_bot_closeserver_ec91b3049d27c3d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec91b3049d27c3d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec91b3049d27c3d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec91b3049d27c3d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec91b3049d27c3d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec91b3049d27c3d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec91b3049d27c3d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec91b3049d27c3d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec91b3049d27c3d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec91b3049d27c3d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec91b3049d27c3d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec91b3049d27c3d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec91b3049d27c3d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec91b3049d27c3d0)]
    fn rust_ec91b3049d27c3d0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec91b3049d27c3d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec91b3049d27c3d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC91B3049D27C3D0,
        GROUP_NAME,
        "count_rust_bot_closeserver_ec91b3049d27c3d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec91b3049d27c3d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec91b3049d27c3d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec91b3049d27c3d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec91b3049d27c3d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec91b3049d27c3d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec91b3049d27c3d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec91b3049d27c3d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec91b3049d27c3d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec91b3049d27c3d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec91b3049d27c3d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec91b3049d27c3d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec91b3049d27c3d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec91b3049d27c3d0)]
    fn reference_ec91b3049d27c3d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec91b3049d27c3d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecc7f7b3e540f672(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECC7F7B3E540F672,
        GROUP_NAME,
        "count_rust_m_odinjpe_ecc7f7b3e540f672"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecc7f7b3e540f672)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecc7f7b3e540f672)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecc7f7b3e540f672)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecc7f7b3e540f672)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecc7f7b3e540f672)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecc7f7b3e540f672)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecc7f7b3e540f672)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecc7f7b3e540f672)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecc7f7b3e540f672)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecc7f7b3e540f672)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecc7f7b3e540f672)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecc7f7b3e540f672)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecc7f7b3e540f672)]
    fn rust_ecc7f7b3e540f672(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecc7f7b3e540f672"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecc7f7b3e540f672(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECC7F7B3E540F672,
        GROUP_NAME,
        "count_rust_m_odinjpe_ecc7f7b3e540f672"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecc7f7b3e540f672)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecc7f7b3e540f672)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecc7f7b3e540f672)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecc7f7b3e540f672)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecc7f7b3e540f672)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecc7f7b3e540f672)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecc7f7b3e540f672)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecc7f7b3e540f672)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecc7f7b3e540f672)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecc7f7b3e540f672)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecc7f7b3e540f672)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecc7f7b3e540f672)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecc7f7b3e540f672)]
    fn reference_ecc7f7b3e540f672(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecc7f7b3e540f672"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed769766520fbf85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED769766520FBF85,
        GROUP_NAME,
        "count_rust_n_ame_email_client_ed769766520fbf85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed769766520fbf85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed769766520fbf85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed769766520fbf85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed769766520fbf85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed769766520fbf85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed769766520fbf85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed769766520fbf85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed769766520fbf85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed769766520fbf85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed769766520fbf85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed769766520fbf85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed769766520fbf85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed769766520fbf85)]
    fn rust_ed769766520fbf85(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed769766520fbf85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed769766520fbf85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED769766520FBF85,
        GROUP_NAME,
        "count_rust_n_ame_email_client_ed769766520fbf85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed769766520fbf85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed769766520fbf85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed769766520fbf85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed769766520fbf85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed769766520fbf85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed769766520fbf85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed769766520fbf85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed769766520fbf85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed769766520fbf85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed769766520fbf85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed769766520fbf85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed769766520fbf85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed769766520fbf85)]
    fn reference_ed769766520fbf85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed769766520fbf85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef986802a47fb116(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF986802A47FB116,
        GROUP_NAME,
        "count_rust_t_mrinfoto_ef986802a47fb116"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef986802a47fb116)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef986802a47fb116)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef986802a47fb116)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef986802a47fb116)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef986802a47fb116)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef986802a47fb116)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef986802a47fb116)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef986802a47fb116)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef986802a47fb116)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef986802a47fb116)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef986802a47fb116)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef986802a47fb116)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef986802a47fb116)]
    fn rust_ef986802a47fb116(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef986802a47fb116"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef986802a47fb116(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF986802A47FB116,
        GROUP_NAME,
        "count_rust_t_mrinfoto_ef986802a47fb116"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef986802a47fb116)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef986802a47fb116)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef986802a47fb116)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef986802a47fb116)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef986802a47fb116)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef986802a47fb116)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef986802a47fb116)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef986802a47fb116)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef986802a47fb116)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef986802a47fb116)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef986802a47fb116)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef986802a47fb116)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef986802a47fb116)]
    fn reference_ef986802a47fb116(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef986802a47fb116"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f187d7f7be14c22a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F187D7F7BE14C22A,
        GROUP_NAME,
        "count_rust_s_hadowtech_rat_f187d7f7be14c22a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f187d7f7be14c22a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f187d7f7be14c22a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f187d7f7be14c22a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f187d7f7be14c22a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f187d7f7be14c22a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f187d7f7be14c22a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f187d7f7be14c22a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f187d7f7be14c22a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f187d7f7be14c22a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f187d7f7be14c22a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f187d7f7be14c22a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f187d7f7be14c22a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f187d7f7be14c22a)]
    fn rust_f187d7f7be14c22a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f187d7f7be14c22a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f187d7f7be14c22a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F187D7F7BE14C22A,
        GROUP_NAME,
        "count_rust_s_hadowtech_rat_f187d7f7be14c22a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f187d7f7be14c22a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f187d7f7be14c22a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f187d7f7be14c22a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f187d7f7be14c22a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f187d7f7be14c22a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f187d7f7be14c22a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f187d7f7be14c22a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f187d7f7be14c22a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f187d7f7be14c22a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f187d7f7be14c22a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f187d7f7be14c22a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f187d7f7be14c22a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f187d7f7be14c22a)]
    fn reference_f187d7f7be14c22a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f187d7f7be14c22a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f25e44dea6b77f86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F25E44DEA6B77F86,
        GROUP_NAME,
        "count_rust_x_tremerat_f25e44dea6b77f86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f25e44dea6b77f86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f25e44dea6b77f86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f25e44dea6b77f86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f25e44dea6b77f86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f25e44dea6b77f86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f25e44dea6b77f86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f25e44dea6b77f86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f25e44dea6b77f86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f25e44dea6b77f86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f25e44dea6b77f86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f25e44dea6b77f86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f25e44dea6b77f86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f25e44dea6b77f86)]
    fn rust_f25e44dea6b77f86(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f25e44dea6b77f86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f25e44dea6b77f86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F25E44DEA6B77F86,
        GROUP_NAME,
        "count_rust_x_tremerat_f25e44dea6b77f86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f25e44dea6b77f86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f25e44dea6b77f86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f25e44dea6b77f86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f25e44dea6b77f86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f25e44dea6b77f86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f25e44dea6b77f86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f25e44dea6b77f86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f25e44dea6b77f86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f25e44dea6b77f86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f25e44dea6b77f86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f25e44dea6b77f86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f25e44dea6b77f86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f25e44dea6b77f86)]
    fn reference_f25e44dea6b77f86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f25e44dea6b77f86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f72af39138d7e05a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F72AF39138D7E05A,
        GROUP_NAME,
        "count_rust_m_odapi_f72af39138d7e05a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f72af39138d7e05a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f72af39138d7e05a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f72af39138d7e05a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f72af39138d7e05a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f72af39138d7e05a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f72af39138d7e05a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f72af39138d7e05a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f72af39138d7e05a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f72af39138d7e05a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f72af39138d7e05a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f72af39138d7e05a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f72af39138d7e05a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f72af39138d7e05a)]
    fn rust_f72af39138d7e05a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f72af39138d7e05a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f72af39138d7e05a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F72AF39138D7E05A,
        GROUP_NAME,
        "count_rust_m_odapi_f72af39138d7e05a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f72af39138d7e05a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f72af39138d7e05a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f72af39138d7e05a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f72af39138d7e05a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f72af39138d7e05a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f72af39138d7e05a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f72af39138d7e05a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f72af39138d7e05a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f72af39138d7e05a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f72af39138d7e05a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f72af39138d7e05a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f72af39138d7e05a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f72af39138d7e05a)]
    fn reference_f72af39138d7e05a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f72af39138d7e05a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa4721d2f5472b8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA4721D2F5472B8C,
        GROUP_NAME,
        "count_rust_c_md_exe_c_fa4721d2f5472b8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa4721d2f5472b8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa4721d2f5472b8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa4721d2f5472b8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa4721d2f5472b8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa4721d2f5472b8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa4721d2f5472b8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa4721d2f5472b8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa4721d2f5472b8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa4721d2f5472b8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa4721d2f5472b8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa4721d2f5472b8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa4721d2f5472b8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa4721d2f5472b8c)]
    fn rust_fa4721d2f5472b8c(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa4721d2f5472b8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa4721d2f5472b8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA4721D2F5472B8C,
        GROUP_NAME,
        "count_rust_c_md_exe_c_fa4721d2f5472b8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa4721d2f5472b8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa4721d2f5472b8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa4721d2f5472b8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa4721d2f5472b8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa4721d2f5472b8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa4721d2f5472b8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa4721d2f5472b8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa4721d2f5472b8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa4721d2f5472b8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa4721d2f5472b8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa4721d2f5472b8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa4721d2f5472b8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa4721d2f5472b8c)]
    fn reference_fa4721d2f5472b8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa4721d2f5472b8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc26ed1a39950e2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC26ED1A39950E2D,
        GROUP_NAME,
        "count_rust_e_ngine_started_fc26ed1a39950e2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc26ed1a39950e2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc26ed1a39950e2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc26ed1a39950e2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc26ed1a39950e2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc26ed1a39950e2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc26ed1a39950e2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc26ed1a39950e2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc26ed1a39950e2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc26ed1a39950e2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc26ed1a39950e2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc26ed1a39950e2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc26ed1a39950e2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc26ed1a39950e2d)]
    fn rust_fc26ed1a39950e2d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc26ed1a39950e2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc26ed1a39950e2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC26ED1A39950E2D,
        GROUP_NAME,
        "count_rust_e_ngine_started_fc26ed1a39950e2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc26ed1a39950e2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc26ed1a39950e2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc26ed1a39950e2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc26ed1a39950e2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc26ed1a39950e2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc26ed1a39950e2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc26ed1a39950e2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc26ed1a39950e2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc26ed1a39950e2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc26ed1a39950e2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc26ed1a39950e2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc26ed1a39950e2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc26ed1a39950e2d)]
    fn reference_fc26ed1a39950e2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc26ed1a39950e2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fdf09afb5c7c535d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FDF09AFB5C7C535D,
        GROUP_NAME,
        "count_rust_i_m_going_to_fdf09afb5c7c535d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fdf09afb5c7c535d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fdf09afb5c7c535d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fdf09afb5c7c535d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fdf09afb5c7c535d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fdf09afb5c7c535d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fdf09afb5c7c535d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fdf09afb5c7c535d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fdf09afb5c7c535d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fdf09afb5c7c535d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fdf09afb5c7c535d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fdf09afb5c7c535d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fdf09afb5c7c535d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fdf09afb5c7c535d)]
    fn rust_fdf09afb5c7c535d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fdf09afb5c7c535d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdf09afb5c7c535d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDF09AFB5C7C535D,
        GROUP_NAME,
        "count_rust_i_m_going_to_fdf09afb5c7c535d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdf09afb5c7c535d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdf09afb5c7c535d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdf09afb5c7c535d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdf09afb5c7c535d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdf09afb5c7c535d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdf09afb5c7c535d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdf09afb5c7c535d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdf09afb5c7c535d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdf09afb5c7c535d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdf09afb5c7c535d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdf09afb5c7c535d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdf09afb5c7c535d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdf09afb5c7c535d)]
    fn reference_fdf09afb5c7c535d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdf09afb5c7c535d"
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
                criterion::BenchmarkId::new(RUST_CD2E944223079E43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd2e944223079e43(regime);
                    bencher.iter(|| rust_cd2e944223079e43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD2E944223079E43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd2e944223079e43(regime);
                    bencher.iter(|| reference_cd2e944223079e43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD2E9A422307A875.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd2e9a422307a875(regime);
                    bencher.iter(|| rust_cd2e9a422307a875(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD2E9A422307A875.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd2e9a422307a875(regime);
                    bencher.iter(|| reference_cd2e9a422307a875(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDDB7C717DEA64F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cddb7c717dea64f5(regime);
                    bencher.iter(|| rust_cddb7c717dea64f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDDB7C717DEA64F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cddb7c717dea64f5(regime);
                    bencher.iter(|| reference_cddb7c717dea64f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF0672A8DB60EF0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf0672a8db60ef0b(regime);
                    bencher.iter(|| rust_cf0672a8db60ef0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF0672A8DB60EF0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf0672a8db60ef0b(regime);
                    bencher.iter(|| reference_cf0672a8db60ef0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D558CA25CBCE571F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d558ca25cbce571f(regime);
                    bencher.iter(|| rust_d558ca25cbce571f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D558CA25CBCE571F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d558ca25cbce571f(regime);
                    bencher.iter(|| reference_d558ca25cbce571f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5922A8A3EB4FAA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5922a8a3eb4faa3(regime);
                    bencher.iter(|| rust_d5922a8a3eb4faa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5922A8A3EB4FAA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5922a8a3eb4faa3(regime);
                    bencher.iter(|| reference_d5922a8a3eb4faa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5EA2C84D9DBFDFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5ea2c84d9dbfdfa(regime);
                    bencher.iter(|| rust_d5ea2c84d9dbfdfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5EA2C84D9DBFDFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5ea2c84d9dbfdfa(regime);
                    bencher.iter(|| reference_d5ea2c84d9dbfdfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D623DC46A7B5A2DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d623dc46a7b5a2dc(regime);
                    bencher.iter(|| rust_d623dc46a7b5a2dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D623DC46A7B5A2DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d623dc46a7b5a2dc(regime);
                    bencher.iter(|| reference_d623dc46a7b5a2dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D823EC038178E3B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d823ec038178e3b2(regime);
                    bencher.iter(|| rust_d823ec038178e3b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D823EC038178E3B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d823ec038178e3b2(regime);
                    bencher.iter(|| reference_d823ec038178e3b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA6FE86F7745D1AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da6fe86f7745d1aa(regime);
                    bencher.iter(|| rust_da6fe86f7745d1aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA6FE86F7745D1AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da6fe86f7745d1aa(regime);
                    bencher.iter(|| reference_da6fe86f7745d1aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC99FCBF55FD63A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc99fcbf55fd63a4(regime);
                    bencher.iter(|| rust_dc99fcbf55fd63a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC99FCBF55FD63A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc99fcbf55fd63a4(regime);
                    bencher.iter(|| reference_dc99fcbf55fd63a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD3EFE783D169FD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd3efe783d169fd6(regime);
                    bencher.iter(|| rust_dd3efe783d169fd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD3EFE783D169FD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd3efe783d169fd6(regime);
                    bencher.iter(|| reference_dd3efe783d169fd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD43CD4E80D7DD92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd43cd4e80d7dd92(regime);
                    bencher.iter(|| rust_dd43cd4e80d7dd92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD43CD4E80D7DD92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd43cd4e80d7dd92(regime);
                    bencher.iter(|| reference_dd43cd4e80d7dd92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0C9E0E244071E5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0c9e0e244071e5b(regime);
                    bencher.iter(|| rust_e0c9e0e244071e5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0C9E0E244071E5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0c9e0e244071e5b(regime);
                    bencher.iter(|| reference_e0c9e0e244071e5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E13A8179793EDFAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e13a8179793edfac(regime);
                    bencher.iter(|| rust_e13a8179793edfac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E13A8179793EDFAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e13a8179793edfac(regime);
                    bencher.iter(|| reference_e13a8179793edfac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E380186E444EAD13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e380186e444ead13(regime);
                    bencher.iter(|| rust_e380186e444ead13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E380186E444EAD13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e380186e444ead13(regime);
                    bencher.iter(|| reference_e380186e444ead13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E440109FB693DA25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e440109fb693da25(regime);
                    bencher.iter(|| rust_e440109fb693da25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E440109FB693DA25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e440109fb693da25(regime);
                    bencher.iter(|| reference_e440109fb693da25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4D33CB1FD6C50A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4d33cb1fd6c50a1(regime);
                    bencher.iter(|| rust_e4d33cb1fd6c50a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4D33CB1FD6C50A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4d33cb1fd6c50a1(regime);
                    bencher.iter(|| reference_e4d33cb1fd6c50a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5C8DC7017CA30E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5c8dc7017ca30e6(regime);
                    bencher.iter(|| rust_e5c8dc7017ca30e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5C8DC7017CA30E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5c8dc7017ca30e6(regime);
                    bencher.iter(|| reference_e5c8dc7017ca30e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6CA16C7A09E60F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6ca16c7a09e60f1(regime);
                    bencher.iter(|| rust_e6ca16c7a09e60f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6CA16C7A09E60F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6ca16c7a09e60f1(regime);
                    bencher.iter(|| reference_e6ca16c7a09e60f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9020E00A500F935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9020e00a500f935(regime);
                    bencher.iter(|| rust_e9020e00a500f935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9020E00A500F935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9020e00a500f935(regime);
                    bencher.iter(|| reference_e9020e00a500f935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAB68730C637E072.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eab68730c637e072(regime);
                    bencher.iter(|| rust_eab68730c637e072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAB68730C637E072.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eab68730c637e072(regime);
                    bencher.iter(|| reference_eab68730c637e072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC91B3049D27C3D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec91b3049d27c3d0(regime);
                    bencher.iter(|| rust_ec91b3049d27c3d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC91B3049D27C3D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec91b3049d27c3d0(regime);
                    bencher.iter(|| reference_ec91b3049d27c3d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECC7F7B3E540F672.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecc7f7b3e540f672(regime);
                    bencher.iter(|| rust_ecc7f7b3e540f672(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECC7F7B3E540F672.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecc7f7b3e540f672(regime);
                    bencher.iter(|| reference_ecc7f7b3e540f672(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED769766520FBF85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed769766520fbf85(regime);
                    bencher.iter(|| rust_ed769766520fbf85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED769766520FBF85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed769766520fbf85(regime);
                    bencher.iter(|| reference_ed769766520fbf85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF986802A47FB116.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef986802a47fb116(regime);
                    bencher.iter(|| rust_ef986802a47fb116(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF986802A47FB116.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef986802a47fb116(regime);
                    bencher.iter(|| reference_ef986802a47fb116(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F187D7F7BE14C22A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f187d7f7be14c22a(regime);
                    bencher.iter(|| rust_f187d7f7be14c22a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F187D7F7BE14C22A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f187d7f7be14c22a(regime);
                    bencher.iter(|| reference_f187d7f7be14c22a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F25E44DEA6B77F86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f25e44dea6b77f86(regime);
                    bencher.iter(|| rust_f25e44dea6b77f86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F25E44DEA6B77F86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f25e44dea6b77f86(regime);
                    bencher.iter(|| reference_f25e44dea6b77f86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F72AF39138D7E05A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f72af39138d7e05a(regime);
                    bencher.iter(|| rust_f72af39138d7e05a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F72AF39138D7E05A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f72af39138d7e05a(regime);
                    bencher.iter(|| reference_f72af39138d7e05a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA4721D2F5472B8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa4721d2f5472b8c(regime);
                    bencher.iter(|| rust_fa4721d2f5472b8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA4721D2F5472B8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa4721d2f5472b8c(regime);
                    bencher.iter(|| reference_fa4721d2f5472b8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC26ED1A39950E2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc26ed1a39950e2d(regime);
                    bencher.iter(|| rust_fc26ed1a39950e2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC26ED1A39950E2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc26ed1a39950e2d(regime);
                    bencher.iter(|| reference_fc26ed1a39950e2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDF09AFB5C7C535D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fdf09afb5c7c535d(regime);
                    bencher.iter(|| rust_fdf09afb5c7c535d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDF09AFB5C7C535D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdf09afb5c7c535d(regime);
                    bencher.iter(|| reference_fdf09afb5c7c535d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_CD2E944223079E43 , REFERENCE_CD2E944223079E43 , RUST_CD2E9A422307A875 , REFERENCE_CD2E9A422307A875 , RUST_CDDB7C717DEA64F5 , REFERENCE_CDDB7C717DEA64F5 , RUST_CF0672A8DB60EF0B , REFERENCE_CF0672A8DB60EF0B , RUST_D558CA25CBCE571F , REFERENCE_D558CA25CBCE571F , RUST_D5922A8A3EB4FAA3 , REFERENCE_D5922A8A3EB4FAA3 , RUST_D5EA2C84D9DBFDFA , REFERENCE_D5EA2C84D9DBFDFA , RUST_D623DC46A7B5A2DC , REFERENCE_D623DC46A7B5A2DC , RUST_D823EC038178E3B2 , REFERENCE_D823EC038178E3B2 , RUST_DA6FE86F7745D1AA , REFERENCE_DA6FE86F7745D1AA , RUST_DC99FCBF55FD63A4 , REFERENCE_DC99FCBF55FD63A4 , RUST_DD3EFE783D169FD6 , REFERENCE_DD3EFE783D169FD6 , RUST_DD43CD4E80D7DD92 , REFERENCE_DD43CD4E80D7DD92 , RUST_E0C9E0E244071E5B , REFERENCE_E0C9E0E244071E5B , RUST_E13A8179793EDFAC , REFERENCE_E13A8179793EDFAC , RUST_E380186E444EAD13 , REFERENCE_E380186E444EAD13 , RUST_E440109FB693DA25 , REFERENCE_E440109FB693DA25 , RUST_E4D33CB1FD6C50A1 , REFERENCE_E4D33CB1FD6C50A1 , RUST_E5C8DC7017CA30E6 , REFERENCE_E5C8DC7017CA30E6 , RUST_E6CA16C7A09E60F1 , REFERENCE_E6CA16C7A09E60F1 , RUST_E9020E00A500F935 , REFERENCE_E9020E00A500F935 , RUST_EAB68730C637E072 , REFERENCE_EAB68730C637E072 , RUST_EC91B3049D27C3D0 , REFERENCE_EC91B3049D27C3D0 , RUST_ECC7F7B3E540F672 , REFERENCE_ECC7F7B3E540F672 , RUST_ED769766520FBF85 , REFERENCE_ED769766520FBF85 , RUST_EF986802A47FB116 , REFERENCE_EF986802A47FB116 , RUST_F187D7F7BE14C22A , REFERENCE_F187D7F7BE14C22A , RUST_F25E44DEA6B77F86 , REFERENCE_F25E44DEA6B77F86 , RUST_F72AF39138D7E05A , REFERENCE_F72AF39138D7E05A , RUST_FA4721D2F5472B8C , REFERENCE_FA4721D2F5472B8C , RUST_FC26ED1A39950E2D , REFERENCE_FC26ED1A39950E2D , RUST_FDF09AFB5C7C535D , REFERENCE_FDF09AFB5C7C535D] , } , } ,);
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
