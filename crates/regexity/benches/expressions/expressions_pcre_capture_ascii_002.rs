//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_capture_ascii_002";
regexity::regex!(Native0, "(m)odSpread", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(m)odSpread", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(b)ootkit_x64driver", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(b)ootkit_x64driver", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(m)odInfect", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(m)odInfect", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(L)ook ma, no thread id\\! \\\\\\\\o\\/",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(L)ook ma, no thread id\\! \\\\\\\\o\\/",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(Custom)-Feed Reader", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(Custom)-Feed Reader", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(m)odICallBack", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(m)odICallBack", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(b)ootkit_x32driver", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(b)ootkit_x32driver", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(m)odCrypt", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(m)odCrypt", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(U)nActiveOnlineKeylogger", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(U)nActiveOnlineKeylogger", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(t)mrUDP", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(t)mrUDP", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(HbbTV)/1\\.1\\.1 \\(;;;;;\\) Maple_2011",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(HbbTV)/1\\.1\\.1 \\(;;;;;\\) Maple_2011",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(A)PPLICATION,PROTOCOL,USERNAME,PASSWORD",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(A)PPLICATION,PROTOCOL,USERNAME,PASSWORD",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(U)nitInjectProcess", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(U)nitInjectProcess", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(R)eceive", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(R)eceive", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(t)mrSprid", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(t)mrSprid", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(t)mrTCP", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(t)mrTCP", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(D)ownloadData", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(D)ownloadData", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(u)112Q00000000\\.dat", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(u)112Q00000000\\.dat", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(t)mrAlive", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(t)mrAlive", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(m)odHijack", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(m)odHijack", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(O)SFullName", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(O)SFullName", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(m)odIInet", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(m)odIInet", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(t)mrInaktivitet", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(t)mrInaktivitet", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(Android) Gingerbread", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(Android) Gingerbread", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(VRE);", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(VRE);", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(t)mrCountdown", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(t)mrCountdown", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(L)ocking doors", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(L)ocking doors", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(S)UBMREMOTESHELL", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(S)UBMREMOTESHELL", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(BREW);", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(BREW);", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(t)mrAlarms", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(t)mrAlarms", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(A)CTIVEREMOTESHELL", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(A)CTIVEREMOTESHELL", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(C)lick to start the program", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(C)lick to start the program", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3140usize,
        id: "1bf65b609185f775",
        pattern: "(m)odSpread",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 3011usize,
        id: "23220c0abf5cae8f",
        pattern: "(b)ootkit_x64driver",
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
        index: 3130usize,
        id: "23cce58af6e05147",
        pattern: "(m)odInfect",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 2005usize,
        id: "26a3ac53bde93e46",
        pattern: "(L)ook ma, no thread id\\! \\\\\\\\o\\/",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 1906usize,
        id: "276062af030e890d",
        pattern: "(Custom)-Feed Reader",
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
        index: 3128usize,
        id: "27d1ceda5adeb6c6",
        pattern: "(m)odICallBack",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 3010usize,
        id: "2c08dcc3fcfbbb74",
        pattern: "(b)ootkit_x32driver",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 3125usize,
        id: "2ee1c82bf536e4f6",
        pattern: "(m)odCrypt",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 2207usize,
        id: "2f5955fdcfde08d3",
        pattern: "(U)nActiveOnlineKeylogger",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 3216usize,
        id: "2fd56b4d5f87b00a",
        pattern: "(t)mrUDP",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 1969usize,
        id: "30170e704667d718",
        pattern: "(HbbTV)/1\\.1\\.1 \\(;;;;;\\) Maple_2011",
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
        index: 1791usize,
        id: "30de07a73e077649",
        pattern: "(A)PPLICATION,PROTOCOL,USERNAME,PASSWORD",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 2212usize,
        id: "312a6cc4d4b13292",
        pattern: "(U)nitInjectProcess",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Xtreme.yar",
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
        index: 2120usize,
        id: "31b49c41f6844599",
        pattern: "(R)eceive",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Njrat.yar",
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
        index: 3214usize,
        id: "325b0d224960b277",
        pattern: "(t)mrSprid",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 3215usize,
        id: "36dc844d630be6e2",
        pattern: "(t)mrTCP",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 1911usize,
        id: "36fa1c1f8a796834",
        pattern: "(D)ownloadData",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Njrat.yar",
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
        index: 3223usize,
        id: "37474649507348ad",
        pattern: "(u)112Q00000000\\.dat",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 3196usize,
        id: "374adf0be304f370",
        pattern: "(t)mrAlive",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 3127usize,
        id: "3c0dc1365a518c06",
        pattern: "(m)odHijack",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 2054usize,
        id: "3cd5f19d6986a906",
        pattern: "(O)SFullName",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Njrat.yar",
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
        index: 3129usize,
        id: "3d8c57c5b3420e0f",
        pattern: "(m)odIInet",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 3207usize,
        id: "3d9a3d4aca093303",
        pattern: "(t)mrInaktivitet",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 1824usize,
        id: "430cdd8137b65cdb",
        pattern: "(Android) Gingerbread",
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
        index: 2226usize,
        id: "443ea2821538e57e",
        pattern: "(VRE);",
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
        index: 3201usize,
        id: "49b19dac1bd3cfde",
        pattern: "(t)mrCountdown",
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
        index: 2004usize,
        id: "4a157fe24a1dc434",
        pattern: "(L)ocking doors",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 2137usize,
        id: "4fa9a1bc2a97dbcd",
        pattern: "(S)UBMREMOTESHELL",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 1844usize,
        id: "522aeb137fc8623f",
        pattern: "(BREW);",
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
        index: 3195usize,
        id: "5617f7ec4cd8e315",
        pattern: "(t)mrAlarms",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 1790usize,
        id: "5698dbf99c5e2b8c",
        pattern: "(A)CTIVEREMOTESHELL",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 1859usize,
        id: "5a6e738abb9a68a8",
        pattern: "(C)lick to start the program",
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
    fn setup_rust_1bf65b609185f775(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BF65B609185F775,
        GROUP_NAME,
        "count_rust_m_odspread_1bf65b609185f775"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1bf65b609185f775)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bf65b609185f775)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bf65b609185f775)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bf65b609185f775)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bf65b609185f775)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bf65b609185f775)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bf65b609185f775)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bf65b609185f775)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bf65b609185f775)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bf65b609185f775)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bf65b609185f775)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bf65b609185f775)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bf65b609185f775)]
    fn rust_1bf65b609185f775(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bf65b609185f775"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bf65b609185f775(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BF65B609185F775,
        GROUP_NAME,
        "count_rust_m_odspread_1bf65b609185f775"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bf65b609185f775)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bf65b609185f775)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bf65b609185f775)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bf65b609185f775)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bf65b609185f775)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bf65b609185f775)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bf65b609185f775)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bf65b609185f775)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bf65b609185f775)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bf65b609185f775)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bf65b609185f775)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bf65b609185f775)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bf65b609185f775)]
    fn reference_1bf65b609185f775(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bf65b609185f775"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23220c0abf5cae8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23220C0ABF5CAE8F,
        GROUP_NAME,
        "count_rust_b_ootkit_x64driver_23220c0abf5cae8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23220c0abf5cae8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23220c0abf5cae8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23220c0abf5cae8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23220c0abf5cae8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23220c0abf5cae8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23220c0abf5cae8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23220c0abf5cae8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23220c0abf5cae8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23220c0abf5cae8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23220c0abf5cae8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23220c0abf5cae8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23220c0abf5cae8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23220c0abf5cae8f)]
    fn rust_23220c0abf5cae8f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23220c0abf5cae8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23220c0abf5cae8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23220C0ABF5CAE8F,
        GROUP_NAME,
        "count_rust_b_ootkit_x64driver_23220c0abf5cae8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23220c0abf5cae8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23220c0abf5cae8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23220c0abf5cae8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23220c0abf5cae8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23220c0abf5cae8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23220c0abf5cae8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23220c0abf5cae8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23220c0abf5cae8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23220c0abf5cae8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23220c0abf5cae8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23220c0abf5cae8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23220c0abf5cae8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23220c0abf5cae8f)]
    fn reference_23220c0abf5cae8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23220c0abf5cae8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23cce58af6e05147(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23CCE58AF6E05147,
        GROUP_NAME,
        "count_rust_m_odinfect_23cce58af6e05147"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23cce58af6e05147)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23cce58af6e05147)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23cce58af6e05147)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23cce58af6e05147)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23cce58af6e05147)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23cce58af6e05147)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23cce58af6e05147)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23cce58af6e05147)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23cce58af6e05147)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23cce58af6e05147)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23cce58af6e05147)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23cce58af6e05147)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23cce58af6e05147)]
    fn rust_23cce58af6e05147(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23cce58af6e05147"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23cce58af6e05147(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23CCE58AF6E05147,
        GROUP_NAME,
        "count_rust_m_odinfect_23cce58af6e05147"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23cce58af6e05147)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23cce58af6e05147)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23cce58af6e05147)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23cce58af6e05147)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23cce58af6e05147)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23cce58af6e05147)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23cce58af6e05147)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23cce58af6e05147)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23cce58af6e05147)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23cce58af6e05147)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23cce58af6e05147)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23cce58af6e05147)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23cce58af6e05147)]
    fn reference_23cce58af6e05147(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23cce58af6e05147"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26a3ac53bde93e46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26A3AC53BDE93E46,
        GROUP_NAME,
        "count_rust_l_ook_ma_no_26a3ac53bde93e46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26a3ac53bde93e46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26a3ac53bde93e46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26a3ac53bde93e46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26a3ac53bde93e46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26a3ac53bde93e46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26a3ac53bde93e46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26a3ac53bde93e46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26a3ac53bde93e46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26a3ac53bde93e46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26a3ac53bde93e46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26a3ac53bde93e46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26a3ac53bde93e46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26a3ac53bde93e46)]
    fn rust_26a3ac53bde93e46(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26a3ac53bde93e46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26a3ac53bde93e46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26A3AC53BDE93E46,
        GROUP_NAME,
        "count_rust_l_ook_ma_no_26a3ac53bde93e46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26a3ac53bde93e46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26a3ac53bde93e46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26a3ac53bde93e46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26a3ac53bde93e46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26a3ac53bde93e46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26a3ac53bde93e46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26a3ac53bde93e46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26a3ac53bde93e46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26a3ac53bde93e46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26a3ac53bde93e46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26a3ac53bde93e46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26a3ac53bde93e46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26a3ac53bde93e46)]
    fn reference_26a3ac53bde93e46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26a3ac53bde93e46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_276062af030e890d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_276062AF030E890D,
        GROUP_NAME,
        "count_rust_custom_feed_reader_276062af030e890d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_276062af030e890d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_276062af030e890d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_276062af030e890d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_276062af030e890d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_276062af030e890d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_276062af030e890d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_276062af030e890d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_276062af030e890d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_276062af030e890d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_276062af030e890d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_276062af030e890d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_276062af030e890d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_276062af030e890d)]
    fn rust_276062af030e890d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_276062af030e890d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_276062af030e890d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_276062AF030E890D,
        GROUP_NAME,
        "count_rust_custom_feed_reader_276062af030e890d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_276062af030e890d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_276062af030e890d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_276062af030e890d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_276062af030e890d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_276062af030e890d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_276062af030e890d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_276062af030e890d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_276062af030e890d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_276062af030e890d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_276062af030e890d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_276062af030e890d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_276062af030e890d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_276062af030e890d)]
    fn reference_276062af030e890d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_276062af030e890d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27d1ceda5adeb6c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27D1CEDA5ADEB6C6,
        GROUP_NAME,
        "count_rust_m_odicallback_27d1ceda5adeb6c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27d1ceda5adeb6c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27d1ceda5adeb6c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27d1ceda5adeb6c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27d1ceda5adeb6c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27d1ceda5adeb6c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27d1ceda5adeb6c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27d1ceda5adeb6c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27d1ceda5adeb6c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27d1ceda5adeb6c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27d1ceda5adeb6c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27d1ceda5adeb6c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27d1ceda5adeb6c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27d1ceda5adeb6c6)]
    fn rust_27d1ceda5adeb6c6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27d1ceda5adeb6c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27d1ceda5adeb6c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27D1CEDA5ADEB6C6,
        GROUP_NAME,
        "count_rust_m_odicallback_27d1ceda5adeb6c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27d1ceda5adeb6c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27d1ceda5adeb6c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27d1ceda5adeb6c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27d1ceda5adeb6c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27d1ceda5adeb6c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27d1ceda5adeb6c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27d1ceda5adeb6c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27d1ceda5adeb6c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27d1ceda5adeb6c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27d1ceda5adeb6c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27d1ceda5adeb6c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27d1ceda5adeb6c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27d1ceda5adeb6c6)]
    fn reference_27d1ceda5adeb6c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27d1ceda5adeb6c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c08dcc3fcfbbb74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C08DCC3FCFBBB74,
        GROUP_NAME,
        "count_rust_b_ootkit_x32driver_2c08dcc3fcfbbb74"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c08dcc3fcfbbb74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c08dcc3fcfbbb74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c08dcc3fcfbbb74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c08dcc3fcfbbb74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c08dcc3fcfbbb74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c08dcc3fcfbbb74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c08dcc3fcfbbb74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c08dcc3fcfbbb74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c08dcc3fcfbbb74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c08dcc3fcfbbb74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c08dcc3fcfbbb74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c08dcc3fcfbbb74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c08dcc3fcfbbb74)]
    fn rust_2c08dcc3fcfbbb74(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c08dcc3fcfbbb74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c08dcc3fcfbbb74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C08DCC3FCFBBB74,
        GROUP_NAME,
        "count_rust_b_ootkit_x32driver_2c08dcc3fcfbbb74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c08dcc3fcfbbb74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c08dcc3fcfbbb74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c08dcc3fcfbbb74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c08dcc3fcfbbb74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c08dcc3fcfbbb74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c08dcc3fcfbbb74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c08dcc3fcfbbb74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c08dcc3fcfbbb74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c08dcc3fcfbbb74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c08dcc3fcfbbb74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c08dcc3fcfbbb74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c08dcc3fcfbbb74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c08dcc3fcfbbb74)]
    fn reference_2c08dcc3fcfbbb74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c08dcc3fcfbbb74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ee1c82bf536e4f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2EE1C82BF536E4F6,
        GROUP_NAME,
        "count_rust_m_odcrypt_2ee1c82bf536e4f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ee1c82bf536e4f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ee1c82bf536e4f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ee1c82bf536e4f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ee1c82bf536e4f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ee1c82bf536e4f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ee1c82bf536e4f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ee1c82bf536e4f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ee1c82bf536e4f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ee1c82bf536e4f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ee1c82bf536e4f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ee1c82bf536e4f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ee1c82bf536e4f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ee1c82bf536e4f6)]
    fn rust_2ee1c82bf536e4f6(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ee1c82bf536e4f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ee1c82bf536e4f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EE1C82BF536E4F6,
        GROUP_NAME,
        "count_rust_m_odcrypt_2ee1c82bf536e4f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ee1c82bf536e4f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ee1c82bf536e4f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ee1c82bf536e4f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ee1c82bf536e4f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ee1c82bf536e4f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ee1c82bf536e4f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ee1c82bf536e4f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ee1c82bf536e4f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ee1c82bf536e4f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ee1c82bf536e4f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ee1c82bf536e4f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ee1c82bf536e4f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ee1c82bf536e4f6)]
    fn reference_2ee1c82bf536e4f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ee1c82bf536e4f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f5955fdcfde08d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F5955FDCFDE08D3,
        GROUP_NAME,
        "count_rust_u_nactiveonlinekeylogger_2f5955fdcfde08d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f5955fdcfde08d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f5955fdcfde08d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f5955fdcfde08d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f5955fdcfde08d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f5955fdcfde08d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f5955fdcfde08d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f5955fdcfde08d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f5955fdcfde08d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f5955fdcfde08d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f5955fdcfde08d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f5955fdcfde08d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f5955fdcfde08d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f5955fdcfde08d3)]
    fn rust_2f5955fdcfde08d3(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f5955fdcfde08d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f5955fdcfde08d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F5955FDCFDE08D3,
        GROUP_NAME,
        "count_rust_u_nactiveonlinekeylogger_2f5955fdcfde08d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f5955fdcfde08d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f5955fdcfde08d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f5955fdcfde08d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f5955fdcfde08d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f5955fdcfde08d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f5955fdcfde08d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f5955fdcfde08d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f5955fdcfde08d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f5955fdcfde08d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f5955fdcfde08d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f5955fdcfde08d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f5955fdcfde08d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f5955fdcfde08d3)]
    fn reference_2f5955fdcfde08d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f5955fdcfde08d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fd56b4d5f87b00a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FD56B4D5F87B00A,
        GROUP_NAME,
        "count_rust_t_mrudp_2fd56b4d5f87b00a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fd56b4d5f87b00a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fd56b4d5f87b00a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fd56b4d5f87b00a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fd56b4d5f87b00a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fd56b4d5f87b00a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fd56b4d5f87b00a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fd56b4d5f87b00a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fd56b4d5f87b00a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fd56b4d5f87b00a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fd56b4d5f87b00a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fd56b4d5f87b00a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fd56b4d5f87b00a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fd56b4d5f87b00a)]
    fn rust_2fd56b4d5f87b00a(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fd56b4d5f87b00a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fd56b4d5f87b00a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FD56B4D5F87B00A,
        GROUP_NAME,
        "count_rust_t_mrudp_2fd56b4d5f87b00a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fd56b4d5f87b00a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fd56b4d5f87b00a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fd56b4d5f87b00a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fd56b4d5f87b00a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fd56b4d5f87b00a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fd56b4d5f87b00a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fd56b4d5f87b00a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fd56b4d5f87b00a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fd56b4d5f87b00a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fd56b4d5f87b00a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fd56b4d5f87b00a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fd56b4d5f87b00a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fd56b4d5f87b00a)]
    fn reference_2fd56b4d5f87b00a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fd56b4d5f87b00a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30170e704667d718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30170E704667D718,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_30170e704667d718"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30170e704667d718)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30170e704667d718)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30170e704667d718)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30170e704667d718)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30170e704667d718)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30170e704667d718)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30170e704667d718)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30170e704667d718)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30170e704667d718)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30170e704667d718)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30170e704667d718)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30170e704667d718)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30170e704667d718)]
    fn rust_30170e704667d718(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30170e704667d718"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30170e704667d718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30170E704667D718,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_30170e704667d718"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30170e704667d718)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30170e704667d718)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30170e704667d718)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30170e704667d718)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30170e704667d718)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30170e704667d718)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30170e704667d718)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30170e704667d718)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30170e704667d718)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30170e704667d718)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30170e704667d718)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30170e704667d718)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30170e704667d718)]
    fn reference_30170e704667d718(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30170e704667d718"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30de07a73e077649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30DE07A73E077649,
        GROUP_NAME,
        "count_rust_a_pplication_protocol_userna_30de07a73e077649"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30de07a73e077649)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30de07a73e077649)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30de07a73e077649)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30de07a73e077649)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30de07a73e077649)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30de07a73e077649)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30de07a73e077649)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30de07a73e077649)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30de07a73e077649)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30de07a73e077649)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30de07a73e077649)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30de07a73e077649)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30de07a73e077649)]
    fn rust_30de07a73e077649(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30de07a73e077649"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30de07a73e077649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30DE07A73E077649,
        GROUP_NAME,
        "count_rust_a_pplication_protocol_userna_30de07a73e077649"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30de07a73e077649)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30de07a73e077649)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30de07a73e077649)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30de07a73e077649)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30de07a73e077649)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30de07a73e077649)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30de07a73e077649)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30de07a73e077649)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30de07a73e077649)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30de07a73e077649)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30de07a73e077649)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30de07a73e077649)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30de07a73e077649)]
    fn reference_30de07a73e077649(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30de07a73e077649"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_312a6cc4d4b13292(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_312A6CC4D4B13292,
        GROUP_NAME,
        "count_rust_u_nitinjectprocess_312a6cc4d4b13292"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_312a6cc4d4b13292)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_312a6cc4d4b13292)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_312a6cc4d4b13292)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_312a6cc4d4b13292)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_312a6cc4d4b13292)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_312a6cc4d4b13292)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_312a6cc4d4b13292)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_312a6cc4d4b13292)]
    #[bench::space_run(args = (8usize), setup = setup_rust_312a6cc4d4b13292)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_312a6cc4d4b13292)]
    #[bench::alternating(args = (10usize), setup = setup_rust_312a6cc4d4b13292)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_312a6cc4d4b13292)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_312a6cc4d4b13292)]
    fn rust_312a6cc4d4b13292(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_312a6cc4d4b13292"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_312a6cc4d4b13292(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_312A6CC4D4B13292,
        GROUP_NAME,
        "count_rust_u_nitinjectprocess_312a6cc4d4b13292"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_312a6cc4d4b13292)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_312a6cc4d4b13292)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_312a6cc4d4b13292)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_312a6cc4d4b13292)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_312a6cc4d4b13292)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_312a6cc4d4b13292)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_312a6cc4d4b13292)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_312a6cc4d4b13292)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_312a6cc4d4b13292)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_312a6cc4d4b13292)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_312a6cc4d4b13292)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_312a6cc4d4b13292)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_312a6cc4d4b13292)]
    fn reference_312a6cc4d4b13292(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_312a6cc4d4b13292"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31b49c41f6844599(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31B49C41F6844599,
        GROUP_NAME,
        "count_rust_r_eceive_31b49c41f6844599"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31b49c41f6844599)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31b49c41f6844599)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31b49c41f6844599)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31b49c41f6844599)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31b49c41f6844599)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31b49c41f6844599)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31b49c41f6844599)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31b49c41f6844599)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31b49c41f6844599)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31b49c41f6844599)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31b49c41f6844599)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31b49c41f6844599)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31b49c41f6844599)]
    fn rust_31b49c41f6844599(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31b49c41f6844599"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31b49c41f6844599(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31B49C41F6844599,
        GROUP_NAME,
        "count_rust_r_eceive_31b49c41f6844599"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31b49c41f6844599)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31b49c41f6844599)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31b49c41f6844599)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31b49c41f6844599)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31b49c41f6844599)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31b49c41f6844599)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31b49c41f6844599)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31b49c41f6844599)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31b49c41f6844599)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31b49c41f6844599)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31b49c41f6844599)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31b49c41f6844599)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31b49c41f6844599)]
    fn reference_31b49c41f6844599(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31b49c41f6844599"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_325b0d224960b277(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_325B0D224960B277,
        GROUP_NAME,
        "count_rust_t_mrsprid_325b0d224960b277"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_325b0d224960b277)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_325b0d224960b277)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_325b0d224960b277)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_325b0d224960b277)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_325b0d224960b277)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_325b0d224960b277)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_325b0d224960b277)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_325b0d224960b277)]
    #[bench::space_run(args = (8usize), setup = setup_rust_325b0d224960b277)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_325b0d224960b277)]
    #[bench::alternating(args = (10usize), setup = setup_rust_325b0d224960b277)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_325b0d224960b277)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_325b0d224960b277)]
    fn rust_325b0d224960b277(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_325b0d224960b277"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_325b0d224960b277(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_325B0D224960B277,
        GROUP_NAME,
        "count_rust_t_mrsprid_325b0d224960b277"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_325b0d224960b277)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_325b0d224960b277)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_325b0d224960b277)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_325b0d224960b277)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_325b0d224960b277)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_325b0d224960b277)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_325b0d224960b277)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_325b0d224960b277)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_325b0d224960b277)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_325b0d224960b277)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_325b0d224960b277)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_325b0d224960b277)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_325b0d224960b277)]
    fn reference_325b0d224960b277(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_325b0d224960b277"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36dc844d630be6e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36DC844D630BE6E2,
        GROUP_NAME,
        "count_rust_t_mrtcp_36dc844d630be6e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36dc844d630be6e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36dc844d630be6e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36dc844d630be6e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36dc844d630be6e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36dc844d630be6e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36dc844d630be6e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36dc844d630be6e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36dc844d630be6e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36dc844d630be6e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36dc844d630be6e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36dc844d630be6e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36dc844d630be6e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36dc844d630be6e2)]
    fn rust_36dc844d630be6e2(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36dc844d630be6e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36dc844d630be6e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36DC844D630BE6E2,
        GROUP_NAME,
        "count_rust_t_mrtcp_36dc844d630be6e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36dc844d630be6e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36dc844d630be6e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36dc844d630be6e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36dc844d630be6e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36dc844d630be6e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36dc844d630be6e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36dc844d630be6e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36dc844d630be6e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36dc844d630be6e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36dc844d630be6e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36dc844d630be6e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36dc844d630be6e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36dc844d630be6e2)]
    fn reference_36dc844d630be6e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36dc844d630be6e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36fa1c1f8a796834(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36FA1C1F8A796834,
        GROUP_NAME,
        "count_rust_d_ownloaddata_36fa1c1f8a796834"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36fa1c1f8a796834)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36fa1c1f8a796834)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36fa1c1f8a796834)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36fa1c1f8a796834)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36fa1c1f8a796834)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36fa1c1f8a796834)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36fa1c1f8a796834)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36fa1c1f8a796834)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36fa1c1f8a796834)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36fa1c1f8a796834)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36fa1c1f8a796834)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36fa1c1f8a796834)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36fa1c1f8a796834)]
    fn rust_36fa1c1f8a796834(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36fa1c1f8a796834"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36fa1c1f8a796834(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36FA1C1F8A796834,
        GROUP_NAME,
        "count_rust_d_ownloaddata_36fa1c1f8a796834"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36fa1c1f8a796834)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36fa1c1f8a796834)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36fa1c1f8a796834)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36fa1c1f8a796834)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36fa1c1f8a796834)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36fa1c1f8a796834)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36fa1c1f8a796834)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36fa1c1f8a796834)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36fa1c1f8a796834)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36fa1c1f8a796834)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36fa1c1f8a796834)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36fa1c1f8a796834)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36fa1c1f8a796834)]
    fn reference_36fa1c1f8a796834(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36fa1c1f8a796834"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37474649507348ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37474649507348AD,
        GROUP_NAME,
        "count_rust_u_112q00000000_dat_37474649507348ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37474649507348ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37474649507348ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37474649507348ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37474649507348ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37474649507348ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37474649507348ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37474649507348ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37474649507348ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37474649507348ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37474649507348ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37474649507348ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37474649507348ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37474649507348ad)]
    fn rust_37474649507348ad(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37474649507348ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37474649507348ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37474649507348AD,
        GROUP_NAME,
        "count_rust_u_112q00000000_dat_37474649507348ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37474649507348ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37474649507348ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37474649507348ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37474649507348ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37474649507348ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37474649507348ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37474649507348ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37474649507348ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37474649507348ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37474649507348ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37474649507348ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37474649507348ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37474649507348ad)]
    fn reference_37474649507348ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37474649507348ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_374adf0be304f370(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_374ADF0BE304F370,
        GROUP_NAME,
        "count_rust_t_mralive_374adf0be304f370"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_374adf0be304f370)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_374adf0be304f370)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_374adf0be304f370)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_374adf0be304f370)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_374adf0be304f370)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_374adf0be304f370)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_374adf0be304f370)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_374adf0be304f370)]
    #[bench::space_run(args = (8usize), setup = setup_rust_374adf0be304f370)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_374adf0be304f370)]
    #[bench::alternating(args = (10usize), setup = setup_rust_374adf0be304f370)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_374adf0be304f370)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_374adf0be304f370)]
    fn rust_374adf0be304f370(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_374adf0be304f370"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_374adf0be304f370(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_374ADF0BE304F370,
        GROUP_NAME,
        "count_rust_t_mralive_374adf0be304f370"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_374adf0be304f370)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_374adf0be304f370)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_374adf0be304f370)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_374adf0be304f370)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_374adf0be304f370)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_374adf0be304f370)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_374adf0be304f370)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_374adf0be304f370)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_374adf0be304f370)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_374adf0be304f370)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_374adf0be304f370)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_374adf0be304f370)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_374adf0be304f370)]
    fn reference_374adf0be304f370(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_374adf0be304f370"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c0dc1365a518c06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C0DC1365A518C06,
        GROUP_NAME,
        "count_rust_m_odhijack_3c0dc1365a518c06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c0dc1365a518c06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c0dc1365a518c06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c0dc1365a518c06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c0dc1365a518c06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c0dc1365a518c06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c0dc1365a518c06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c0dc1365a518c06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c0dc1365a518c06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c0dc1365a518c06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c0dc1365a518c06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c0dc1365a518c06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c0dc1365a518c06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c0dc1365a518c06)]
    fn rust_3c0dc1365a518c06(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c0dc1365a518c06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c0dc1365a518c06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C0DC1365A518C06,
        GROUP_NAME,
        "count_rust_m_odhijack_3c0dc1365a518c06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c0dc1365a518c06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c0dc1365a518c06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c0dc1365a518c06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c0dc1365a518c06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c0dc1365a518c06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c0dc1365a518c06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c0dc1365a518c06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c0dc1365a518c06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c0dc1365a518c06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c0dc1365a518c06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c0dc1365a518c06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c0dc1365a518c06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c0dc1365a518c06)]
    fn reference_3c0dc1365a518c06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c0dc1365a518c06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3cd5f19d6986a906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3CD5F19D6986A906,
        GROUP_NAME,
        "count_rust_o_sfullname_3cd5f19d6986a906"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3cd5f19d6986a906)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3cd5f19d6986a906)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3cd5f19d6986a906)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3cd5f19d6986a906)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3cd5f19d6986a906)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3cd5f19d6986a906)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3cd5f19d6986a906)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3cd5f19d6986a906)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3cd5f19d6986a906)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3cd5f19d6986a906)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3cd5f19d6986a906)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3cd5f19d6986a906)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3cd5f19d6986a906)]
    fn rust_3cd5f19d6986a906(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3cd5f19d6986a906"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3cd5f19d6986a906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CD5F19D6986A906,
        GROUP_NAME,
        "count_rust_o_sfullname_3cd5f19d6986a906"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3cd5f19d6986a906)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3cd5f19d6986a906)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3cd5f19d6986a906)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3cd5f19d6986a906)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3cd5f19d6986a906)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3cd5f19d6986a906)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3cd5f19d6986a906)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3cd5f19d6986a906)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3cd5f19d6986a906)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3cd5f19d6986a906)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3cd5f19d6986a906)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3cd5f19d6986a906)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3cd5f19d6986a906)]
    fn reference_3cd5f19d6986a906(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3cd5f19d6986a906"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d8c57c5b3420e0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D8C57C5B3420E0F,
        GROUP_NAME,
        "count_rust_m_odiinet_3d8c57c5b3420e0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d8c57c5b3420e0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d8c57c5b3420e0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d8c57c5b3420e0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d8c57c5b3420e0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d8c57c5b3420e0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d8c57c5b3420e0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d8c57c5b3420e0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d8c57c5b3420e0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d8c57c5b3420e0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d8c57c5b3420e0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d8c57c5b3420e0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d8c57c5b3420e0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d8c57c5b3420e0f)]
    fn rust_3d8c57c5b3420e0f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d8c57c5b3420e0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d8c57c5b3420e0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D8C57C5B3420E0F,
        GROUP_NAME,
        "count_rust_m_odiinet_3d8c57c5b3420e0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d8c57c5b3420e0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d8c57c5b3420e0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d8c57c5b3420e0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d8c57c5b3420e0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d8c57c5b3420e0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d8c57c5b3420e0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d8c57c5b3420e0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d8c57c5b3420e0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d8c57c5b3420e0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d8c57c5b3420e0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d8c57c5b3420e0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d8c57c5b3420e0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d8c57c5b3420e0f)]
    fn reference_3d8c57c5b3420e0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d8c57c5b3420e0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d9a3d4aca093303(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D9A3D4ACA093303,
        GROUP_NAME,
        "count_rust_t_mrinaktivitet_3d9a3d4aca093303"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d9a3d4aca093303)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d9a3d4aca093303)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d9a3d4aca093303)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d9a3d4aca093303)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d9a3d4aca093303)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d9a3d4aca093303)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d9a3d4aca093303)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d9a3d4aca093303)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d9a3d4aca093303)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d9a3d4aca093303)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d9a3d4aca093303)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d9a3d4aca093303)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d9a3d4aca093303)]
    fn rust_3d9a3d4aca093303(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d9a3d4aca093303"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d9a3d4aca093303(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D9A3D4ACA093303,
        GROUP_NAME,
        "count_rust_t_mrinaktivitet_3d9a3d4aca093303"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d9a3d4aca093303)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d9a3d4aca093303)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d9a3d4aca093303)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d9a3d4aca093303)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d9a3d4aca093303)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d9a3d4aca093303)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d9a3d4aca093303)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d9a3d4aca093303)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d9a3d4aca093303)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d9a3d4aca093303)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d9a3d4aca093303)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d9a3d4aca093303)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d9a3d4aca093303)]
    fn reference_3d9a3d4aca093303(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d9a3d4aca093303"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_430cdd8137b65cdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_430CDD8137B65CDB,
        GROUP_NAME,
        "count_rust_android_gingerbread_430cdd8137b65cdb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_430cdd8137b65cdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_430cdd8137b65cdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_430cdd8137b65cdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_430cdd8137b65cdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_430cdd8137b65cdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_430cdd8137b65cdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_430cdd8137b65cdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_430cdd8137b65cdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_430cdd8137b65cdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_430cdd8137b65cdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_430cdd8137b65cdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_430cdd8137b65cdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_430cdd8137b65cdb)]
    fn rust_430cdd8137b65cdb(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_430cdd8137b65cdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_430cdd8137b65cdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_430CDD8137B65CDB,
        GROUP_NAME,
        "count_rust_android_gingerbread_430cdd8137b65cdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_430cdd8137b65cdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_430cdd8137b65cdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_430cdd8137b65cdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_430cdd8137b65cdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_430cdd8137b65cdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_430cdd8137b65cdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_430cdd8137b65cdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_430cdd8137b65cdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_430cdd8137b65cdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_430cdd8137b65cdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_430cdd8137b65cdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_430cdd8137b65cdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_430cdd8137b65cdb)]
    fn reference_430cdd8137b65cdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_430cdd8137b65cdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_443ea2821538e57e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_443EA2821538E57E, GROUP_NAME, "count_rust_vre_443ea2821538e57e")]
    #[bench::empty(args = (0usize), setup = setup_rust_443ea2821538e57e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_443ea2821538e57e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_443ea2821538e57e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_443ea2821538e57e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_443ea2821538e57e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_443ea2821538e57e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_443ea2821538e57e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_443ea2821538e57e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_443ea2821538e57e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_443ea2821538e57e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_443ea2821538e57e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_443ea2821538e57e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_443ea2821538e57e)]
    fn rust_443ea2821538e57e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_443ea2821538e57e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_443ea2821538e57e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_443EA2821538E57E,
        GROUP_NAME,
        "count_rust_vre_443ea2821538e57e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_443ea2821538e57e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_443ea2821538e57e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_443ea2821538e57e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_443ea2821538e57e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_443ea2821538e57e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_443ea2821538e57e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_443ea2821538e57e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_443ea2821538e57e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_443ea2821538e57e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_443ea2821538e57e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_443ea2821538e57e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_443ea2821538e57e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_443ea2821538e57e)]
    fn reference_443ea2821538e57e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_443ea2821538e57e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49b19dac1bd3cfde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49B19DAC1BD3CFDE,
        GROUP_NAME,
        "count_rust_t_mrcountdown_49b19dac1bd3cfde"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49b19dac1bd3cfde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49b19dac1bd3cfde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49b19dac1bd3cfde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49b19dac1bd3cfde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49b19dac1bd3cfde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49b19dac1bd3cfde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49b19dac1bd3cfde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49b19dac1bd3cfde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49b19dac1bd3cfde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49b19dac1bd3cfde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49b19dac1bd3cfde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49b19dac1bd3cfde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49b19dac1bd3cfde)]
    fn rust_49b19dac1bd3cfde(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49b19dac1bd3cfde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49b19dac1bd3cfde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49B19DAC1BD3CFDE,
        GROUP_NAME,
        "count_rust_t_mrcountdown_49b19dac1bd3cfde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49b19dac1bd3cfde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49b19dac1bd3cfde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49b19dac1bd3cfde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49b19dac1bd3cfde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49b19dac1bd3cfde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49b19dac1bd3cfde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49b19dac1bd3cfde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49b19dac1bd3cfde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49b19dac1bd3cfde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49b19dac1bd3cfde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49b19dac1bd3cfde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49b19dac1bd3cfde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49b19dac1bd3cfde)]
    fn reference_49b19dac1bd3cfde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49b19dac1bd3cfde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a157fe24a1dc434(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A157FE24A1DC434,
        GROUP_NAME,
        "count_rust_l_ocking_doors_4a157fe24a1dc434"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a157fe24a1dc434)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a157fe24a1dc434)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a157fe24a1dc434)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a157fe24a1dc434)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a157fe24a1dc434)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a157fe24a1dc434)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a157fe24a1dc434)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a157fe24a1dc434)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a157fe24a1dc434)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a157fe24a1dc434)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a157fe24a1dc434)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a157fe24a1dc434)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a157fe24a1dc434)]
    fn rust_4a157fe24a1dc434(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a157fe24a1dc434"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a157fe24a1dc434(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A157FE24A1DC434,
        GROUP_NAME,
        "count_rust_l_ocking_doors_4a157fe24a1dc434"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a157fe24a1dc434)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a157fe24a1dc434)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a157fe24a1dc434)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a157fe24a1dc434)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a157fe24a1dc434)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a157fe24a1dc434)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a157fe24a1dc434)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a157fe24a1dc434)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a157fe24a1dc434)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a157fe24a1dc434)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a157fe24a1dc434)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a157fe24a1dc434)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a157fe24a1dc434)]
    fn reference_4a157fe24a1dc434(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a157fe24a1dc434"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fa9a1bc2a97dbcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FA9A1BC2A97DBCD,
        GROUP_NAME,
        "count_rust_s_ubmremoteshell_4fa9a1bc2a97dbcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fa9a1bc2a97dbcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fa9a1bc2a97dbcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fa9a1bc2a97dbcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fa9a1bc2a97dbcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fa9a1bc2a97dbcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fa9a1bc2a97dbcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fa9a1bc2a97dbcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fa9a1bc2a97dbcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fa9a1bc2a97dbcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fa9a1bc2a97dbcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fa9a1bc2a97dbcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fa9a1bc2a97dbcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fa9a1bc2a97dbcd)]
    fn rust_4fa9a1bc2a97dbcd(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fa9a1bc2a97dbcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fa9a1bc2a97dbcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FA9A1BC2A97DBCD,
        GROUP_NAME,
        "count_rust_s_ubmremoteshell_4fa9a1bc2a97dbcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fa9a1bc2a97dbcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fa9a1bc2a97dbcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fa9a1bc2a97dbcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fa9a1bc2a97dbcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fa9a1bc2a97dbcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fa9a1bc2a97dbcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fa9a1bc2a97dbcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fa9a1bc2a97dbcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fa9a1bc2a97dbcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fa9a1bc2a97dbcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fa9a1bc2a97dbcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fa9a1bc2a97dbcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fa9a1bc2a97dbcd)]
    fn reference_4fa9a1bc2a97dbcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fa9a1bc2a97dbcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_522aeb137fc8623f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_522AEB137FC8623F, GROUP_NAME, "count_rust_brew_522aeb137fc8623f")]
    #[bench::empty(args = (0usize), setup = setup_rust_522aeb137fc8623f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_522aeb137fc8623f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_522aeb137fc8623f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_522aeb137fc8623f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_522aeb137fc8623f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_522aeb137fc8623f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_522aeb137fc8623f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_522aeb137fc8623f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_522aeb137fc8623f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_522aeb137fc8623f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_522aeb137fc8623f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_522aeb137fc8623f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_522aeb137fc8623f)]
    fn rust_522aeb137fc8623f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_522aeb137fc8623f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_522aeb137fc8623f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_522AEB137FC8623F,
        GROUP_NAME,
        "count_rust_brew_522aeb137fc8623f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_522aeb137fc8623f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_522aeb137fc8623f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_522aeb137fc8623f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_522aeb137fc8623f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_522aeb137fc8623f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_522aeb137fc8623f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_522aeb137fc8623f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_522aeb137fc8623f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_522aeb137fc8623f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_522aeb137fc8623f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_522aeb137fc8623f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_522aeb137fc8623f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_522aeb137fc8623f)]
    fn reference_522aeb137fc8623f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_522aeb137fc8623f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5617f7ec4cd8e315(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5617F7EC4CD8E315,
        GROUP_NAME,
        "count_rust_t_mralarms_5617f7ec4cd8e315"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5617f7ec4cd8e315)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5617f7ec4cd8e315)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5617f7ec4cd8e315)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5617f7ec4cd8e315)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5617f7ec4cd8e315)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5617f7ec4cd8e315)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5617f7ec4cd8e315)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5617f7ec4cd8e315)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5617f7ec4cd8e315)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5617f7ec4cd8e315)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5617f7ec4cd8e315)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5617f7ec4cd8e315)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5617f7ec4cd8e315)]
    fn rust_5617f7ec4cd8e315(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5617f7ec4cd8e315"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5617f7ec4cd8e315(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5617F7EC4CD8E315,
        GROUP_NAME,
        "count_rust_t_mralarms_5617f7ec4cd8e315"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5617f7ec4cd8e315)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5617f7ec4cd8e315)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5617f7ec4cd8e315)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5617f7ec4cd8e315)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5617f7ec4cd8e315)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5617f7ec4cd8e315)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5617f7ec4cd8e315)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5617f7ec4cd8e315)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5617f7ec4cd8e315)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5617f7ec4cd8e315)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5617f7ec4cd8e315)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5617f7ec4cd8e315)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5617f7ec4cd8e315)]
    fn reference_5617f7ec4cd8e315(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5617f7ec4cd8e315"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5698dbf99c5e2b8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5698DBF99C5E2B8C,
        GROUP_NAME,
        "count_rust_a_ctiveremoteshell_5698dbf99c5e2b8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5698dbf99c5e2b8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5698dbf99c5e2b8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5698dbf99c5e2b8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5698dbf99c5e2b8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5698dbf99c5e2b8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5698dbf99c5e2b8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5698dbf99c5e2b8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5698dbf99c5e2b8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5698dbf99c5e2b8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5698dbf99c5e2b8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5698dbf99c5e2b8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5698dbf99c5e2b8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5698dbf99c5e2b8c)]
    fn rust_5698dbf99c5e2b8c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5698dbf99c5e2b8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5698dbf99c5e2b8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5698DBF99C5E2B8C,
        GROUP_NAME,
        "count_rust_a_ctiveremoteshell_5698dbf99c5e2b8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5698dbf99c5e2b8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5698dbf99c5e2b8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5698dbf99c5e2b8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5698dbf99c5e2b8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5698dbf99c5e2b8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5698dbf99c5e2b8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5698dbf99c5e2b8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5698dbf99c5e2b8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5698dbf99c5e2b8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5698dbf99c5e2b8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5698dbf99c5e2b8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5698dbf99c5e2b8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5698dbf99c5e2b8c)]
    fn reference_5698dbf99c5e2b8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5698dbf99c5e2b8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a6e738abb9a68a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A6E738ABB9A68A8,
        GROUP_NAME,
        "count_rust_c_lick_to_start_5a6e738abb9a68a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a6e738abb9a68a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a6e738abb9a68a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a6e738abb9a68a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a6e738abb9a68a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a6e738abb9a68a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a6e738abb9a68a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a6e738abb9a68a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a6e738abb9a68a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a6e738abb9a68a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a6e738abb9a68a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a6e738abb9a68a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a6e738abb9a68a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a6e738abb9a68a8)]
    fn rust_5a6e738abb9a68a8(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a6e738abb9a68a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a6e738abb9a68a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A6E738ABB9A68A8,
        GROUP_NAME,
        "count_rust_c_lick_to_start_5a6e738abb9a68a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a6e738abb9a68a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a6e738abb9a68a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a6e738abb9a68a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a6e738abb9a68a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a6e738abb9a68a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a6e738abb9a68a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a6e738abb9a68a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a6e738abb9a68a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a6e738abb9a68a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a6e738abb9a68a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a6e738abb9a68a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a6e738abb9a68a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a6e738abb9a68a8)]
    fn reference_5a6e738abb9a68a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a6e738abb9a68a8"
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
                criterion::BenchmarkId::new(RUST_1BF65B609185F775.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bf65b609185f775(regime);
                    bencher.iter(|| rust_1bf65b609185f775(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BF65B609185F775.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bf65b609185f775(regime);
                    bencher.iter(|| reference_1bf65b609185f775(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23220C0ABF5CAE8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23220c0abf5cae8f(regime);
                    bencher.iter(|| rust_23220c0abf5cae8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23220C0ABF5CAE8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23220c0abf5cae8f(regime);
                    bencher.iter(|| reference_23220c0abf5cae8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23CCE58AF6E05147.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23cce58af6e05147(regime);
                    bencher.iter(|| rust_23cce58af6e05147(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23CCE58AF6E05147.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23cce58af6e05147(regime);
                    bencher.iter(|| reference_23cce58af6e05147(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26A3AC53BDE93E46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26a3ac53bde93e46(regime);
                    bencher.iter(|| rust_26a3ac53bde93e46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26A3AC53BDE93E46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26a3ac53bde93e46(regime);
                    bencher.iter(|| reference_26a3ac53bde93e46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_276062AF030E890D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_276062af030e890d(regime);
                    bencher.iter(|| rust_276062af030e890d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_276062AF030E890D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_276062af030e890d(regime);
                    bencher.iter(|| reference_276062af030e890d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27D1CEDA5ADEB6C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27d1ceda5adeb6c6(regime);
                    bencher.iter(|| rust_27d1ceda5adeb6c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27D1CEDA5ADEB6C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27d1ceda5adeb6c6(regime);
                    bencher.iter(|| reference_27d1ceda5adeb6c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C08DCC3FCFBBB74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c08dcc3fcfbbb74(regime);
                    bencher.iter(|| rust_2c08dcc3fcfbbb74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C08DCC3FCFBBB74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c08dcc3fcfbbb74(regime);
                    bencher.iter(|| reference_2c08dcc3fcfbbb74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2EE1C82BF536E4F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ee1c82bf536e4f6(regime);
                    bencher.iter(|| rust_2ee1c82bf536e4f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EE1C82BF536E4F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ee1c82bf536e4f6(regime);
                    bencher.iter(|| reference_2ee1c82bf536e4f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F5955FDCFDE08D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f5955fdcfde08d3(regime);
                    bencher.iter(|| rust_2f5955fdcfde08d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F5955FDCFDE08D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f5955fdcfde08d3(regime);
                    bencher.iter(|| reference_2f5955fdcfde08d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FD56B4D5F87B00A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fd56b4d5f87b00a(regime);
                    bencher.iter(|| rust_2fd56b4d5f87b00a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FD56B4D5F87B00A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fd56b4d5f87b00a(regime);
                    bencher.iter(|| reference_2fd56b4d5f87b00a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30170E704667D718.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30170e704667d718(regime);
                    bencher.iter(|| rust_30170e704667d718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30170E704667D718.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30170e704667d718(regime);
                    bencher.iter(|| reference_30170e704667d718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30DE07A73E077649.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30de07a73e077649(regime);
                    bencher.iter(|| rust_30de07a73e077649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30DE07A73E077649.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30de07a73e077649(regime);
                    bencher.iter(|| reference_30de07a73e077649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_312A6CC4D4B13292.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_312a6cc4d4b13292(regime);
                    bencher.iter(|| rust_312a6cc4d4b13292(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_312A6CC4D4B13292.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_312a6cc4d4b13292(regime);
                    bencher.iter(|| reference_312a6cc4d4b13292(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31B49C41F6844599.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31b49c41f6844599(regime);
                    bencher.iter(|| rust_31b49c41f6844599(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31B49C41F6844599.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31b49c41f6844599(regime);
                    bencher.iter(|| reference_31b49c41f6844599(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_325B0D224960B277.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_325b0d224960b277(regime);
                    bencher.iter(|| rust_325b0d224960b277(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_325B0D224960B277.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_325b0d224960b277(regime);
                    bencher.iter(|| reference_325b0d224960b277(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36DC844D630BE6E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36dc844d630be6e2(regime);
                    bencher.iter(|| rust_36dc844d630be6e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36DC844D630BE6E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36dc844d630be6e2(regime);
                    bencher.iter(|| reference_36dc844d630be6e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36FA1C1F8A796834.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36fa1c1f8a796834(regime);
                    bencher.iter(|| rust_36fa1c1f8a796834(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36FA1C1F8A796834.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36fa1c1f8a796834(regime);
                    bencher.iter(|| reference_36fa1c1f8a796834(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37474649507348AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37474649507348ad(regime);
                    bencher.iter(|| rust_37474649507348ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37474649507348AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37474649507348ad(regime);
                    bencher.iter(|| reference_37474649507348ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_374ADF0BE304F370.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_374adf0be304f370(regime);
                    bencher.iter(|| rust_374adf0be304f370(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_374ADF0BE304F370.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_374adf0be304f370(regime);
                    bencher.iter(|| reference_374adf0be304f370(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C0DC1365A518C06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c0dc1365a518c06(regime);
                    bencher.iter(|| rust_3c0dc1365a518c06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C0DC1365A518C06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c0dc1365a518c06(regime);
                    bencher.iter(|| reference_3c0dc1365a518c06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CD5F19D6986A906.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3cd5f19d6986a906(regime);
                    bencher.iter(|| rust_3cd5f19d6986a906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CD5F19D6986A906.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3cd5f19d6986a906(regime);
                    bencher.iter(|| reference_3cd5f19d6986a906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D8C57C5B3420E0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d8c57c5b3420e0f(regime);
                    bencher.iter(|| rust_3d8c57c5b3420e0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D8C57C5B3420E0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d8c57c5b3420e0f(regime);
                    bencher.iter(|| reference_3d8c57c5b3420e0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D9A3D4ACA093303.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d9a3d4aca093303(regime);
                    bencher.iter(|| rust_3d9a3d4aca093303(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D9A3D4ACA093303.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d9a3d4aca093303(regime);
                    bencher.iter(|| reference_3d9a3d4aca093303(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_430CDD8137B65CDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_430cdd8137b65cdb(regime);
                    bencher.iter(|| rust_430cdd8137b65cdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_430CDD8137B65CDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_430cdd8137b65cdb(regime);
                    bencher.iter(|| reference_430cdd8137b65cdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_443EA2821538E57E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_443ea2821538e57e(regime);
                    bencher.iter(|| rust_443ea2821538e57e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_443EA2821538E57E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_443ea2821538e57e(regime);
                    bencher.iter(|| reference_443ea2821538e57e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49B19DAC1BD3CFDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49b19dac1bd3cfde(regime);
                    bencher.iter(|| rust_49b19dac1bd3cfde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49B19DAC1BD3CFDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49b19dac1bd3cfde(regime);
                    bencher.iter(|| reference_49b19dac1bd3cfde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A157FE24A1DC434.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a157fe24a1dc434(regime);
                    bencher.iter(|| rust_4a157fe24a1dc434(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A157FE24A1DC434.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a157fe24a1dc434(regime);
                    bencher.iter(|| reference_4a157fe24a1dc434(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FA9A1BC2A97DBCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fa9a1bc2a97dbcd(regime);
                    bencher.iter(|| rust_4fa9a1bc2a97dbcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FA9A1BC2A97DBCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fa9a1bc2a97dbcd(regime);
                    bencher.iter(|| reference_4fa9a1bc2a97dbcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_522AEB137FC8623F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_522aeb137fc8623f(regime);
                    bencher.iter(|| rust_522aeb137fc8623f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_522AEB137FC8623F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_522aeb137fc8623f(regime);
                    bencher.iter(|| reference_522aeb137fc8623f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5617F7EC4CD8E315.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5617f7ec4cd8e315(regime);
                    bencher.iter(|| rust_5617f7ec4cd8e315(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5617F7EC4CD8E315.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5617f7ec4cd8e315(regime);
                    bencher.iter(|| reference_5617f7ec4cd8e315(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5698DBF99C5E2B8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5698dbf99c5e2b8c(regime);
                    bencher.iter(|| rust_5698dbf99c5e2b8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5698DBF99C5E2B8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5698dbf99c5e2b8c(regime);
                    bencher.iter(|| reference_5698dbf99c5e2b8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A6E738ABB9A68A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a6e738abb9a68a8(regime);
                    bencher.iter(|| rust_5a6e738abb9a68a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A6E738ABB9A68A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a6e738abb9a68a8(regime);
                    bencher.iter(|| reference_5a6e738abb9a68a8(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_1BF65B609185F775 , REFERENCE_1BF65B609185F775 , RUST_23220C0ABF5CAE8F , REFERENCE_23220C0ABF5CAE8F , RUST_23CCE58AF6E05147 , REFERENCE_23CCE58AF6E05147 , RUST_26A3AC53BDE93E46 , REFERENCE_26A3AC53BDE93E46 , RUST_276062AF030E890D , REFERENCE_276062AF030E890D , RUST_27D1CEDA5ADEB6C6 , REFERENCE_27D1CEDA5ADEB6C6 , RUST_2C08DCC3FCFBBB74 , REFERENCE_2C08DCC3FCFBBB74 , RUST_2EE1C82BF536E4F6 , REFERENCE_2EE1C82BF536E4F6 , RUST_2F5955FDCFDE08D3 , REFERENCE_2F5955FDCFDE08D3 , RUST_2FD56B4D5F87B00A , REFERENCE_2FD56B4D5F87B00A , RUST_30170E704667D718 , REFERENCE_30170E704667D718 , RUST_30DE07A73E077649 , REFERENCE_30DE07A73E077649 , RUST_312A6CC4D4B13292 , REFERENCE_312A6CC4D4B13292 , RUST_31B49C41F6844599 , REFERENCE_31B49C41F6844599 , RUST_325B0D224960B277 , REFERENCE_325B0D224960B277 , RUST_36DC844D630BE6E2 , REFERENCE_36DC844D630BE6E2 , RUST_36FA1C1F8A796834 , REFERENCE_36FA1C1F8A796834 , RUST_37474649507348AD , REFERENCE_37474649507348AD , RUST_374ADF0BE304F370 , REFERENCE_374ADF0BE304F370 , RUST_3C0DC1365A518C06 , REFERENCE_3C0DC1365A518C06 , RUST_3CD5F19D6986A906 , REFERENCE_3CD5F19D6986A906 , RUST_3D8C57C5B3420E0F , REFERENCE_3D8C57C5B3420E0F , RUST_3D9A3D4ACA093303 , REFERENCE_3D9A3D4ACA093303 , RUST_430CDD8137B65CDB , REFERENCE_430CDD8137B65CDB , RUST_443EA2821538E57E , REFERENCE_443EA2821538E57E , RUST_49B19DAC1BD3CFDE , REFERENCE_49B19DAC1BD3CFDE , RUST_4A157FE24A1DC434 , REFERENCE_4A157FE24A1DC434 , RUST_4FA9A1BC2A97DBCD , REFERENCE_4FA9A1BC2A97DBCD , RUST_522AEB137FC8623F , REFERENCE_522AEB137FC8623F , RUST_5617F7EC4CD8E315 , REFERENCE_5617F7EC4CD8E315 , RUST_5698DBF99C5E2B8C , REFERENCE_5698DBF99C5E2B8C , RUST_5A6E738ABB9A68A8 , REFERENCE_5A6E738ABB9A68A8] , } , } ,);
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
