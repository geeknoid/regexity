//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_capture_ascii_004";
regexity::regex!(Native0, "(f)113o00000000\\.dat", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(f)113o00000000\\.dat", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(t)mrSpara", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(t)mrSpara", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(WeTab)-Browser", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(WeTab)-Browser", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(#)BOT#URLDownload", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(#)BOT#URLDownload", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(U)pdJob", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(U)pdJob", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(c)md\\.exe \\/k ping 0 & del", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(c)md\\.exe \\/k ping 0 & del", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(F)romBase64String", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(F)romBase64String", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(i)s it ok\\?", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(i)s it ok\\?", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(t)mrIntervalUpdate", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(t)mrIntervalUpdate", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(t)mrDOS", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(t)mrDOS", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(R)otors engaged", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(R)otors engaged", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(S)TUBXTREMEINJECTED", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(S)TUBXTREMEINJECTED", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(m)odRegistry", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(m)odRegistry", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(CFNetwork)/709\\.1", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(CFNetwork)/709\\.1", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(I)NDEX,URL,USERNAME,PASSWORD,USERNAME FIELD,PASSWORD FIELD,FILE,HTTP",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(I)NDEX,URL,USERNAME,PASSWORD,USERNAME FIELD,PASSWORD FIELD,FILE,HTTP",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(F)ormatting bios", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(F)ormatting bios", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(t)mrCheck", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(t)mrCheck", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(t)mrFocus", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(t)mrFocus", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(K)ILLREMOTESHELL", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(K)ILLREMOTESHELL", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(m)odOS", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(m)odOS", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(m)odSS", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(m)odSS", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(U)nitInjectServer", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(U)nitInjectServer", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(#)BOT#RunPrompt", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(#)BOT#RunPrompt", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(c)md\\.exe \\/c ping 0 -n 2 & del",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(c)md\\.exe \\/c ping 0 -n 2 & del", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(t)mrLiveLogger", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(t)mrLiveLogger", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(Obigo)InternetBrowser", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(Obigo)InternetBrowser", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(S)end", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(S)end", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(m)odFuctions", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(m)odFuctions", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(t)mrDoWork", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(t)mrDoWork", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(Replay) AV", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(Replay) AV", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(v)112Q00000000\\.dat", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(v)112Q00000000\\.dat", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(m)sc183Q000\\.dat", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(m)sc183Q000\\.dat", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3051usize,
        id: "9f106585af2c6391",
        pattern: "(f)113o00000000\\.dat",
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
        index: 3213usize,
        id: "a1817b21f804361a",
        pattern: "(t)mrSpara",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 2238usize,
        id: "a3ced7b013298d48",
        pattern: "(WeTab)-Browser",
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
        index: 512usize,
        id: "a575c5c539083156",
        pattern: "(#)BOT#URLDownload",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 2216usize,
        id: "a68709684f89f900",
        pattern: "(U)pdJob",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 3020usize,
        id: "a77e80d9049c5755",
        pattern: "(c)md\\.exe \\/k ping 0 & del",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Njrat.yar",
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
        index: 1938usize,
        id: "ac5562cdcb484136",
        pattern: "(F)romBase64String",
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
        index: 3081usize,
        id: "ac932f59fd56bf72",
        pattern: "(i)s it ok\\?",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 3209usize,
        id: "acca18b33ef221f7",
        pattern: "(t)mrIntervalUpdate",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 3203usize,
        id: "ae20fb4d1620d80b",
        pattern: "(t)mrDOS",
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
        index: 2121usize,
        id: "b02e9008ed22426c",
        pattern: "(R)otors engaged",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 2136usize,
        id: "b25b43a94a0ab245",
        pattern: "(S)TUBXTREMEINJECTED",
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
        index: 3135usize,
        id: "b4291c59c8e1cd6d",
        pattern: "(m)odRegistry",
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
        index: 1878usize,
        id: "b4854700b5ca5b17",
        pattern: "(CFNetwork)/709\\.1",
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
        index: 1982usize,
        id: "b585769e48945edd",
        pattern: "(I)NDEX,URL,USERNAME,PASSWORD,USERNAME FIELD,PASSWORD FIELD,FILE,HTTP",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 1937usize,
        id: "b63ed20dc9ff2b3e",
        pattern: "(F)ormatting bios",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 3200usize,
        id: "b6c53d017b9b2961",
        pattern: "(t)mrCheck",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 3205usize,
        id: "b82cdf1d15319a91",
        pattern: "(t)mrFocus",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 1997usize,
        id: "b98c0cdcf156edc2",
        pattern: "(K)ILLREMOTESHELL",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 3133usize,
        id: "bcd5064111a195a0",
        pattern: "(m)odOS",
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
        index: 3136usize,
        id: "bd33ce4111f1cafc",
        pattern: "(m)odSS",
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
        index: 2213usize,
        id: "bf3e8d761745f8ea",
        pattern: "(U)nitInjectServer",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Xtreme.yar",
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
        index: 510usize,
        id: "bf459c10e0aba088",
        pattern: "(#)BOT#RunPrompt",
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
        index: 3018usize,
        id: "c198bf61dab157cc",
        pattern: "(c)md\\.exe \\/c ping 0 -n 2 & del",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Njrat.yar",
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
        index: 3210usize,
        id: "c38e35d44c4f3365",
        pattern: "(t)mrLiveLogger",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 2064usize,
        id: "c44091001d3af29d",
        pattern: "(Obigo)InternetBrowser",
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
        index: 2139usize,
        id: "c49c5c7b988d2b0c",
        pattern: "(S)end",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Njrat.yar",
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
        index: 3126usize,
        id: "c6d2915c38c179f7",
        pattern: "(m)odFuctions",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 3204usize,
        id: "c8c08547ce5295df",
        pattern: "(t)mrDoWork",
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
        index: 2131usize,
        id: "cbf025611c99f5d2",
        pattern: "(Replay) AV",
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
        index: 3231usize,
        id: "cc2e7b2400888528",
        pattern: "(v)112Q00000000\\.dat",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 3143usize,
        id: "cc771a182b3a6225",
        pattern: "(m)sc183Q000\\.dat",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
    fn setup_rust_9f106585af2c6391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F106585AF2C6391,
        GROUP_NAME,
        "count_rust_f_113o00000000_dat_9f106585af2c6391"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f106585af2c6391)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f106585af2c6391)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f106585af2c6391)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f106585af2c6391)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f106585af2c6391)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f106585af2c6391)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f106585af2c6391)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f106585af2c6391)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f106585af2c6391)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f106585af2c6391)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f106585af2c6391)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f106585af2c6391)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f106585af2c6391)]
    fn rust_9f106585af2c6391(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f106585af2c6391"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f106585af2c6391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F106585AF2C6391,
        GROUP_NAME,
        "count_rust_f_113o00000000_dat_9f106585af2c6391"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f106585af2c6391)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f106585af2c6391)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f106585af2c6391)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f106585af2c6391)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f106585af2c6391)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f106585af2c6391)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f106585af2c6391)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f106585af2c6391)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f106585af2c6391)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f106585af2c6391)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f106585af2c6391)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f106585af2c6391)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f106585af2c6391)]
    fn reference_9f106585af2c6391(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f106585af2c6391"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1817b21f804361a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1817B21F804361A,
        GROUP_NAME,
        "count_rust_t_mrspara_a1817b21f804361a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1817b21f804361a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1817b21f804361a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1817b21f804361a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1817b21f804361a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1817b21f804361a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1817b21f804361a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1817b21f804361a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1817b21f804361a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1817b21f804361a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1817b21f804361a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1817b21f804361a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1817b21f804361a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1817b21f804361a)]
    fn rust_a1817b21f804361a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1817b21f804361a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1817b21f804361a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1817B21F804361A,
        GROUP_NAME,
        "count_rust_t_mrspara_a1817b21f804361a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1817b21f804361a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1817b21f804361a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1817b21f804361a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1817b21f804361a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1817b21f804361a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1817b21f804361a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1817b21f804361a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1817b21f804361a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1817b21f804361a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1817b21f804361a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1817b21f804361a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1817b21f804361a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1817b21f804361a)]
    fn reference_a1817b21f804361a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1817b21f804361a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3ced7b013298d48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3CED7B013298D48,
        GROUP_NAME,
        "count_rust_wetab_browser_a3ced7b013298d48"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3ced7b013298d48)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3ced7b013298d48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3ced7b013298d48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3ced7b013298d48)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3ced7b013298d48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3ced7b013298d48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3ced7b013298d48)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3ced7b013298d48)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3ced7b013298d48)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3ced7b013298d48)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3ced7b013298d48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3ced7b013298d48)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3ced7b013298d48)]
    fn rust_a3ced7b013298d48(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3ced7b013298d48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3ced7b013298d48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3CED7B013298D48,
        GROUP_NAME,
        "count_rust_wetab_browser_a3ced7b013298d48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3ced7b013298d48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3ced7b013298d48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3ced7b013298d48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3ced7b013298d48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3ced7b013298d48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3ced7b013298d48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3ced7b013298d48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3ced7b013298d48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3ced7b013298d48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3ced7b013298d48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3ced7b013298d48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3ced7b013298d48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3ced7b013298d48)]
    fn reference_a3ced7b013298d48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3ced7b013298d48"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a575c5c539083156(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A575C5C539083156,
        GROUP_NAME,
        "count_rust_bot_urldownload_a575c5c539083156"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a575c5c539083156)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a575c5c539083156)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a575c5c539083156)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a575c5c539083156)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a575c5c539083156)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a575c5c539083156)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a575c5c539083156)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a575c5c539083156)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a575c5c539083156)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a575c5c539083156)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a575c5c539083156)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a575c5c539083156)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a575c5c539083156)]
    fn rust_a575c5c539083156(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a575c5c539083156"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a575c5c539083156(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A575C5C539083156,
        GROUP_NAME,
        "count_rust_bot_urldownload_a575c5c539083156"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a575c5c539083156)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a575c5c539083156)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a575c5c539083156)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a575c5c539083156)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a575c5c539083156)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a575c5c539083156)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a575c5c539083156)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a575c5c539083156)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a575c5c539083156)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a575c5c539083156)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a575c5c539083156)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a575c5c539083156)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a575c5c539083156)]
    fn reference_a575c5c539083156(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a575c5c539083156"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a68709684f89f900(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A68709684F89F900,
        GROUP_NAME,
        "count_rust_u_pdjob_a68709684f89f900"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a68709684f89f900)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a68709684f89f900)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a68709684f89f900)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a68709684f89f900)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a68709684f89f900)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a68709684f89f900)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a68709684f89f900)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a68709684f89f900)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a68709684f89f900)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a68709684f89f900)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a68709684f89f900)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a68709684f89f900)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a68709684f89f900)]
    fn rust_a68709684f89f900(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a68709684f89f900"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a68709684f89f900(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A68709684F89F900,
        GROUP_NAME,
        "count_rust_u_pdjob_a68709684f89f900"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a68709684f89f900)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a68709684f89f900)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a68709684f89f900)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a68709684f89f900)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a68709684f89f900)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a68709684f89f900)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a68709684f89f900)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a68709684f89f900)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a68709684f89f900)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a68709684f89f900)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a68709684f89f900)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a68709684f89f900)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a68709684f89f900)]
    fn reference_a68709684f89f900(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a68709684f89f900"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a77e80d9049c5755(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A77E80D9049C5755,
        GROUP_NAME,
        "count_rust_c_md_exe_k_a77e80d9049c5755"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a77e80d9049c5755)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a77e80d9049c5755)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a77e80d9049c5755)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a77e80d9049c5755)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a77e80d9049c5755)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a77e80d9049c5755)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a77e80d9049c5755)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a77e80d9049c5755)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a77e80d9049c5755)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a77e80d9049c5755)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a77e80d9049c5755)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a77e80d9049c5755)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a77e80d9049c5755)]
    fn rust_a77e80d9049c5755(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a77e80d9049c5755"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a77e80d9049c5755(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A77E80D9049C5755,
        GROUP_NAME,
        "count_rust_c_md_exe_k_a77e80d9049c5755"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a77e80d9049c5755)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a77e80d9049c5755)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a77e80d9049c5755)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a77e80d9049c5755)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a77e80d9049c5755)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a77e80d9049c5755)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a77e80d9049c5755)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a77e80d9049c5755)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a77e80d9049c5755)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a77e80d9049c5755)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a77e80d9049c5755)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a77e80d9049c5755)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a77e80d9049c5755)]
    fn reference_a77e80d9049c5755(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a77e80d9049c5755"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac5562cdcb484136(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC5562CDCB484136,
        GROUP_NAME,
        "count_rust_f_rombase64string_ac5562cdcb484136"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac5562cdcb484136)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac5562cdcb484136)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac5562cdcb484136)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac5562cdcb484136)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac5562cdcb484136)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac5562cdcb484136)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac5562cdcb484136)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac5562cdcb484136)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac5562cdcb484136)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac5562cdcb484136)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac5562cdcb484136)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac5562cdcb484136)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac5562cdcb484136)]
    fn rust_ac5562cdcb484136(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac5562cdcb484136"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac5562cdcb484136(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC5562CDCB484136,
        GROUP_NAME,
        "count_rust_f_rombase64string_ac5562cdcb484136"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac5562cdcb484136)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac5562cdcb484136)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac5562cdcb484136)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac5562cdcb484136)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac5562cdcb484136)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac5562cdcb484136)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac5562cdcb484136)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac5562cdcb484136)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac5562cdcb484136)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac5562cdcb484136)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac5562cdcb484136)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac5562cdcb484136)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac5562cdcb484136)]
    fn reference_ac5562cdcb484136(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac5562cdcb484136"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac932f59fd56bf72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC932F59FD56BF72,
        GROUP_NAME,
        "count_rust_i_s_it_ok_ac932f59fd56bf72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac932f59fd56bf72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac932f59fd56bf72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac932f59fd56bf72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac932f59fd56bf72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac932f59fd56bf72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac932f59fd56bf72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac932f59fd56bf72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac932f59fd56bf72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac932f59fd56bf72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac932f59fd56bf72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac932f59fd56bf72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac932f59fd56bf72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac932f59fd56bf72)]
    fn rust_ac932f59fd56bf72(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac932f59fd56bf72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac932f59fd56bf72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC932F59FD56BF72,
        GROUP_NAME,
        "count_rust_i_s_it_ok_ac932f59fd56bf72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac932f59fd56bf72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac932f59fd56bf72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac932f59fd56bf72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac932f59fd56bf72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac932f59fd56bf72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac932f59fd56bf72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac932f59fd56bf72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac932f59fd56bf72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac932f59fd56bf72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac932f59fd56bf72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac932f59fd56bf72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac932f59fd56bf72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac932f59fd56bf72)]
    fn reference_ac932f59fd56bf72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac932f59fd56bf72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acca18b33ef221f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACCA18B33EF221F7,
        GROUP_NAME,
        "count_rust_t_mrintervalupdate_acca18b33ef221f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acca18b33ef221f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acca18b33ef221f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acca18b33ef221f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acca18b33ef221f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acca18b33ef221f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acca18b33ef221f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acca18b33ef221f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acca18b33ef221f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acca18b33ef221f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acca18b33ef221f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acca18b33ef221f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acca18b33ef221f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acca18b33ef221f7)]
    fn rust_acca18b33ef221f7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acca18b33ef221f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acca18b33ef221f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACCA18B33EF221F7,
        GROUP_NAME,
        "count_rust_t_mrintervalupdate_acca18b33ef221f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acca18b33ef221f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acca18b33ef221f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acca18b33ef221f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acca18b33ef221f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acca18b33ef221f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acca18b33ef221f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acca18b33ef221f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acca18b33ef221f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acca18b33ef221f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acca18b33ef221f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acca18b33ef221f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acca18b33ef221f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acca18b33ef221f7)]
    fn reference_acca18b33ef221f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acca18b33ef221f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae20fb4d1620d80b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE20FB4D1620D80B,
        GROUP_NAME,
        "count_rust_t_mrdos_ae20fb4d1620d80b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae20fb4d1620d80b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae20fb4d1620d80b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae20fb4d1620d80b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae20fb4d1620d80b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae20fb4d1620d80b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae20fb4d1620d80b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae20fb4d1620d80b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae20fb4d1620d80b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae20fb4d1620d80b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae20fb4d1620d80b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae20fb4d1620d80b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae20fb4d1620d80b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae20fb4d1620d80b)]
    fn rust_ae20fb4d1620d80b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae20fb4d1620d80b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae20fb4d1620d80b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE20FB4D1620D80B,
        GROUP_NAME,
        "count_rust_t_mrdos_ae20fb4d1620d80b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae20fb4d1620d80b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae20fb4d1620d80b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae20fb4d1620d80b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae20fb4d1620d80b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae20fb4d1620d80b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae20fb4d1620d80b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae20fb4d1620d80b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae20fb4d1620d80b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae20fb4d1620d80b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae20fb4d1620d80b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae20fb4d1620d80b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae20fb4d1620d80b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae20fb4d1620d80b)]
    fn reference_ae20fb4d1620d80b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae20fb4d1620d80b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b02e9008ed22426c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B02E9008ED22426C,
        GROUP_NAME,
        "count_rust_r_otors_engaged_b02e9008ed22426c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b02e9008ed22426c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b02e9008ed22426c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b02e9008ed22426c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b02e9008ed22426c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b02e9008ed22426c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b02e9008ed22426c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b02e9008ed22426c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b02e9008ed22426c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b02e9008ed22426c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b02e9008ed22426c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b02e9008ed22426c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b02e9008ed22426c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b02e9008ed22426c)]
    fn rust_b02e9008ed22426c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b02e9008ed22426c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b02e9008ed22426c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B02E9008ED22426C,
        GROUP_NAME,
        "count_rust_r_otors_engaged_b02e9008ed22426c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b02e9008ed22426c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b02e9008ed22426c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b02e9008ed22426c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b02e9008ed22426c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b02e9008ed22426c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b02e9008ed22426c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b02e9008ed22426c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b02e9008ed22426c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b02e9008ed22426c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b02e9008ed22426c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b02e9008ed22426c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b02e9008ed22426c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b02e9008ed22426c)]
    fn reference_b02e9008ed22426c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b02e9008ed22426c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b25b43a94a0ab245(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B25B43A94A0AB245,
        GROUP_NAME,
        "count_rust_s_tubxtremeinjected_b25b43a94a0ab245"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b25b43a94a0ab245)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b25b43a94a0ab245)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b25b43a94a0ab245)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b25b43a94a0ab245)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b25b43a94a0ab245)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b25b43a94a0ab245)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b25b43a94a0ab245)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b25b43a94a0ab245)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b25b43a94a0ab245)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b25b43a94a0ab245)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b25b43a94a0ab245)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b25b43a94a0ab245)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b25b43a94a0ab245)]
    fn rust_b25b43a94a0ab245(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b25b43a94a0ab245"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b25b43a94a0ab245(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B25B43A94A0AB245,
        GROUP_NAME,
        "count_rust_s_tubxtremeinjected_b25b43a94a0ab245"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b25b43a94a0ab245)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b25b43a94a0ab245)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b25b43a94a0ab245)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b25b43a94a0ab245)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b25b43a94a0ab245)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b25b43a94a0ab245)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b25b43a94a0ab245)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b25b43a94a0ab245)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b25b43a94a0ab245)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b25b43a94a0ab245)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b25b43a94a0ab245)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b25b43a94a0ab245)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b25b43a94a0ab245)]
    fn reference_b25b43a94a0ab245(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b25b43a94a0ab245"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4291c59c8e1cd6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4291C59C8E1CD6D,
        GROUP_NAME,
        "count_rust_m_odregistry_b4291c59c8e1cd6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4291c59c8e1cd6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4291c59c8e1cd6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4291c59c8e1cd6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4291c59c8e1cd6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4291c59c8e1cd6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4291c59c8e1cd6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4291c59c8e1cd6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4291c59c8e1cd6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4291c59c8e1cd6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4291c59c8e1cd6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4291c59c8e1cd6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4291c59c8e1cd6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4291c59c8e1cd6d)]
    fn rust_b4291c59c8e1cd6d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4291c59c8e1cd6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4291c59c8e1cd6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4291C59C8E1CD6D,
        GROUP_NAME,
        "count_rust_m_odregistry_b4291c59c8e1cd6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4291c59c8e1cd6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4291c59c8e1cd6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4291c59c8e1cd6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4291c59c8e1cd6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4291c59c8e1cd6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4291c59c8e1cd6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4291c59c8e1cd6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4291c59c8e1cd6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4291c59c8e1cd6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4291c59c8e1cd6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4291c59c8e1cd6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4291c59c8e1cd6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4291c59c8e1cd6d)]
    fn reference_b4291c59c8e1cd6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4291c59c8e1cd6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4854700b5ca5b17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4854700B5CA5B17,
        GROUP_NAME,
        "count_rust_cfnetwork_709_1_b4854700b5ca5b17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4854700b5ca5b17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4854700b5ca5b17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4854700b5ca5b17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4854700b5ca5b17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4854700b5ca5b17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4854700b5ca5b17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4854700b5ca5b17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4854700b5ca5b17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4854700b5ca5b17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4854700b5ca5b17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4854700b5ca5b17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4854700b5ca5b17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4854700b5ca5b17)]
    fn rust_b4854700b5ca5b17(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4854700b5ca5b17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4854700b5ca5b17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4854700B5CA5B17,
        GROUP_NAME,
        "count_rust_cfnetwork_709_1_b4854700b5ca5b17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4854700b5ca5b17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4854700b5ca5b17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4854700b5ca5b17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4854700b5ca5b17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4854700b5ca5b17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4854700b5ca5b17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4854700b5ca5b17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4854700b5ca5b17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4854700b5ca5b17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4854700b5ca5b17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4854700b5ca5b17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4854700b5ca5b17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4854700b5ca5b17)]
    fn reference_b4854700b5ca5b17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4854700b5ca5b17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b585769e48945edd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B585769E48945EDD,
        GROUP_NAME,
        "count_rust_i_ndex_url_username_b585769e48945edd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b585769e48945edd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b585769e48945edd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b585769e48945edd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b585769e48945edd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b585769e48945edd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b585769e48945edd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b585769e48945edd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b585769e48945edd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b585769e48945edd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b585769e48945edd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b585769e48945edd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b585769e48945edd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b585769e48945edd)]
    fn rust_b585769e48945edd(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b585769e48945edd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b585769e48945edd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B585769E48945EDD,
        GROUP_NAME,
        "count_rust_i_ndex_url_username_b585769e48945edd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b585769e48945edd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b585769e48945edd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b585769e48945edd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b585769e48945edd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b585769e48945edd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b585769e48945edd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b585769e48945edd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b585769e48945edd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b585769e48945edd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b585769e48945edd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b585769e48945edd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b585769e48945edd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b585769e48945edd)]
    fn reference_b585769e48945edd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b585769e48945edd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b63ed20dc9ff2b3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B63ED20DC9FF2B3E,
        GROUP_NAME,
        "count_rust_f_ormatting_bios_b63ed20dc9ff2b3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b63ed20dc9ff2b3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b63ed20dc9ff2b3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b63ed20dc9ff2b3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b63ed20dc9ff2b3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b63ed20dc9ff2b3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b63ed20dc9ff2b3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b63ed20dc9ff2b3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b63ed20dc9ff2b3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b63ed20dc9ff2b3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b63ed20dc9ff2b3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b63ed20dc9ff2b3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b63ed20dc9ff2b3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b63ed20dc9ff2b3e)]
    fn rust_b63ed20dc9ff2b3e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b63ed20dc9ff2b3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b63ed20dc9ff2b3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B63ED20DC9FF2B3E,
        GROUP_NAME,
        "count_rust_f_ormatting_bios_b63ed20dc9ff2b3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b63ed20dc9ff2b3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b63ed20dc9ff2b3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b63ed20dc9ff2b3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b63ed20dc9ff2b3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b63ed20dc9ff2b3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b63ed20dc9ff2b3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b63ed20dc9ff2b3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b63ed20dc9ff2b3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b63ed20dc9ff2b3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b63ed20dc9ff2b3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b63ed20dc9ff2b3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b63ed20dc9ff2b3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b63ed20dc9ff2b3e)]
    fn reference_b63ed20dc9ff2b3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b63ed20dc9ff2b3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6c53d017b9b2961(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6C53D017B9B2961,
        GROUP_NAME,
        "count_rust_t_mrcheck_b6c53d017b9b2961"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6c53d017b9b2961)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6c53d017b9b2961)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6c53d017b9b2961)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6c53d017b9b2961)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6c53d017b9b2961)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6c53d017b9b2961)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6c53d017b9b2961)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6c53d017b9b2961)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6c53d017b9b2961)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6c53d017b9b2961)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6c53d017b9b2961)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6c53d017b9b2961)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6c53d017b9b2961)]
    fn rust_b6c53d017b9b2961(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6c53d017b9b2961"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6c53d017b9b2961(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6C53D017B9B2961,
        GROUP_NAME,
        "count_rust_t_mrcheck_b6c53d017b9b2961"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6c53d017b9b2961)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6c53d017b9b2961)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6c53d017b9b2961)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6c53d017b9b2961)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6c53d017b9b2961)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6c53d017b9b2961)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6c53d017b9b2961)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6c53d017b9b2961)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6c53d017b9b2961)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6c53d017b9b2961)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6c53d017b9b2961)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6c53d017b9b2961)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6c53d017b9b2961)]
    fn reference_b6c53d017b9b2961(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6c53d017b9b2961"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b82cdf1d15319a91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B82CDF1D15319A91,
        GROUP_NAME,
        "count_rust_t_mrfocus_b82cdf1d15319a91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b82cdf1d15319a91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b82cdf1d15319a91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b82cdf1d15319a91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b82cdf1d15319a91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b82cdf1d15319a91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b82cdf1d15319a91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b82cdf1d15319a91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b82cdf1d15319a91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b82cdf1d15319a91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b82cdf1d15319a91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b82cdf1d15319a91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b82cdf1d15319a91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b82cdf1d15319a91)]
    fn rust_b82cdf1d15319a91(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b82cdf1d15319a91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b82cdf1d15319a91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B82CDF1D15319A91,
        GROUP_NAME,
        "count_rust_t_mrfocus_b82cdf1d15319a91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b82cdf1d15319a91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b82cdf1d15319a91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b82cdf1d15319a91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b82cdf1d15319a91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b82cdf1d15319a91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b82cdf1d15319a91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b82cdf1d15319a91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b82cdf1d15319a91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b82cdf1d15319a91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b82cdf1d15319a91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b82cdf1d15319a91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b82cdf1d15319a91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b82cdf1d15319a91)]
    fn reference_b82cdf1d15319a91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b82cdf1d15319a91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b98c0cdcf156edc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B98C0CDCF156EDC2,
        GROUP_NAME,
        "count_rust_k_illremoteshell_b98c0cdcf156edc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b98c0cdcf156edc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b98c0cdcf156edc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b98c0cdcf156edc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b98c0cdcf156edc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b98c0cdcf156edc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b98c0cdcf156edc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b98c0cdcf156edc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b98c0cdcf156edc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b98c0cdcf156edc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b98c0cdcf156edc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b98c0cdcf156edc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b98c0cdcf156edc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b98c0cdcf156edc2)]
    fn rust_b98c0cdcf156edc2(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b98c0cdcf156edc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b98c0cdcf156edc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B98C0CDCF156EDC2,
        GROUP_NAME,
        "count_rust_k_illremoteshell_b98c0cdcf156edc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b98c0cdcf156edc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b98c0cdcf156edc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b98c0cdcf156edc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b98c0cdcf156edc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b98c0cdcf156edc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b98c0cdcf156edc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b98c0cdcf156edc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b98c0cdcf156edc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b98c0cdcf156edc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b98c0cdcf156edc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b98c0cdcf156edc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b98c0cdcf156edc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b98c0cdcf156edc2)]
    fn reference_b98c0cdcf156edc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b98c0cdcf156edc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcd5064111a195a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCD5064111A195A0,
        GROUP_NAME,
        "count_rust_m_odos_bcd5064111a195a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcd5064111a195a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcd5064111a195a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcd5064111a195a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcd5064111a195a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcd5064111a195a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcd5064111a195a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcd5064111a195a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcd5064111a195a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcd5064111a195a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcd5064111a195a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcd5064111a195a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcd5064111a195a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcd5064111a195a0)]
    fn rust_bcd5064111a195a0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcd5064111a195a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcd5064111a195a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCD5064111A195A0,
        GROUP_NAME,
        "count_rust_m_odos_bcd5064111a195a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcd5064111a195a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcd5064111a195a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcd5064111a195a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcd5064111a195a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcd5064111a195a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcd5064111a195a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcd5064111a195a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcd5064111a195a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcd5064111a195a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcd5064111a195a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcd5064111a195a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcd5064111a195a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcd5064111a195a0)]
    fn reference_bcd5064111a195a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcd5064111a195a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd33ce4111f1cafc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD33CE4111F1CAFC,
        GROUP_NAME,
        "count_rust_m_odss_bd33ce4111f1cafc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd33ce4111f1cafc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd33ce4111f1cafc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd33ce4111f1cafc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd33ce4111f1cafc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd33ce4111f1cafc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd33ce4111f1cafc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd33ce4111f1cafc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd33ce4111f1cafc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd33ce4111f1cafc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd33ce4111f1cafc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd33ce4111f1cafc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd33ce4111f1cafc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd33ce4111f1cafc)]
    fn rust_bd33ce4111f1cafc(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd33ce4111f1cafc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd33ce4111f1cafc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD33CE4111F1CAFC,
        GROUP_NAME,
        "count_rust_m_odss_bd33ce4111f1cafc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd33ce4111f1cafc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd33ce4111f1cafc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd33ce4111f1cafc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd33ce4111f1cafc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd33ce4111f1cafc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd33ce4111f1cafc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd33ce4111f1cafc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd33ce4111f1cafc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd33ce4111f1cafc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd33ce4111f1cafc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd33ce4111f1cafc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd33ce4111f1cafc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd33ce4111f1cafc)]
    fn reference_bd33ce4111f1cafc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd33ce4111f1cafc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf3e8d761745f8ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF3E8D761745F8EA,
        GROUP_NAME,
        "count_rust_u_nitinjectserver_bf3e8d761745f8ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf3e8d761745f8ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf3e8d761745f8ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf3e8d761745f8ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf3e8d761745f8ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf3e8d761745f8ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf3e8d761745f8ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf3e8d761745f8ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf3e8d761745f8ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf3e8d761745f8ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf3e8d761745f8ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf3e8d761745f8ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf3e8d761745f8ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf3e8d761745f8ea)]
    fn rust_bf3e8d761745f8ea(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf3e8d761745f8ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf3e8d761745f8ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF3E8D761745F8EA,
        GROUP_NAME,
        "count_rust_u_nitinjectserver_bf3e8d761745f8ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf3e8d761745f8ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf3e8d761745f8ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf3e8d761745f8ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf3e8d761745f8ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf3e8d761745f8ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf3e8d761745f8ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf3e8d761745f8ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf3e8d761745f8ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf3e8d761745f8ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf3e8d761745f8ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf3e8d761745f8ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf3e8d761745f8ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf3e8d761745f8ea)]
    fn reference_bf3e8d761745f8ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf3e8d761745f8ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf459c10e0aba088(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF459C10E0ABA088,
        GROUP_NAME,
        "count_rust_bot_runprompt_bf459c10e0aba088"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf459c10e0aba088)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf459c10e0aba088)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf459c10e0aba088)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf459c10e0aba088)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf459c10e0aba088)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf459c10e0aba088)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf459c10e0aba088)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf459c10e0aba088)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf459c10e0aba088)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf459c10e0aba088)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf459c10e0aba088)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf459c10e0aba088)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf459c10e0aba088)]
    fn rust_bf459c10e0aba088(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf459c10e0aba088"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf459c10e0aba088(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF459C10E0ABA088,
        GROUP_NAME,
        "count_rust_bot_runprompt_bf459c10e0aba088"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf459c10e0aba088)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf459c10e0aba088)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf459c10e0aba088)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf459c10e0aba088)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf459c10e0aba088)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf459c10e0aba088)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf459c10e0aba088)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf459c10e0aba088)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf459c10e0aba088)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf459c10e0aba088)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf459c10e0aba088)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf459c10e0aba088)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf459c10e0aba088)]
    fn reference_bf459c10e0aba088(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf459c10e0aba088"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c198bf61dab157cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C198BF61DAB157CC,
        GROUP_NAME,
        "count_rust_c_md_exe_c_c198bf61dab157cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c198bf61dab157cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c198bf61dab157cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c198bf61dab157cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c198bf61dab157cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c198bf61dab157cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c198bf61dab157cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c198bf61dab157cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c198bf61dab157cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c198bf61dab157cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c198bf61dab157cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c198bf61dab157cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c198bf61dab157cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c198bf61dab157cc)]
    fn rust_c198bf61dab157cc(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c198bf61dab157cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c198bf61dab157cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C198BF61DAB157CC,
        GROUP_NAME,
        "count_rust_c_md_exe_c_c198bf61dab157cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c198bf61dab157cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c198bf61dab157cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c198bf61dab157cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c198bf61dab157cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c198bf61dab157cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c198bf61dab157cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c198bf61dab157cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c198bf61dab157cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c198bf61dab157cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c198bf61dab157cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c198bf61dab157cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c198bf61dab157cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c198bf61dab157cc)]
    fn reference_c198bf61dab157cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c198bf61dab157cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c38e35d44c4f3365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C38E35D44C4F3365,
        GROUP_NAME,
        "count_rust_t_mrlivelogger_c38e35d44c4f3365"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c38e35d44c4f3365)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c38e35d44c4f3365)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c38e35d44c4f3365)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c38e35d44c4f3365)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c38e35d44c4f3365)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c38e35d44c4f3365)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c38e35d44c4f3365)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c38e35d44c4f3365)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c38e35d44c4f3365)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c38e35d44c4f3365)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c38e35d44c4f3365)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c38e35d44c4f3365)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c38e35d44c4f3365)]
    fn rust_c38e35d44c4f3365(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c38e35d44c4f3365"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c38e35d44c4f3365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C38E35D44C4F3365,
        GROUP_NAME,
        "count_rust_t_mrlivelogger_c38e35d44c4f3365"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c38e35d44c4f3365)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c38e35d44c4f3365)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c38e35d44c4f3365)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c38e35d44c4f3365)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c38e35d44c4f3365)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c38e35d44c4f3365)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c38e35d44c4f3365)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c38e35d44c4f3365)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c38e35d44c4f3365)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c38e35d44c4f3365)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c38e35d44c4f3365)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c38e35d44c4f3365)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c38e35d44c4f3365)]
    fn reference_c38e35d44c4f3365(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c38e35d44c4f3365"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c44091001d3af29d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C44091001D3AF29D,
        GROUP_NAME,
        "count_rust_obigo_internetbrowser_c44091001d3af29d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c44091001d3af29d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c44091001d3af29d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c44091001d3af29d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c44091001d3af29d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c44091001d3af29d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c44091001d3af29d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c44091001d3af29d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c44091001d3af29d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c44091001d3af29d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c44091001d3af29d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c44091001d3af29d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c44091001d3af29d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c44091001d3af29d)]
    fn rust_c44091001d3af29d(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c44091001d3af29d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c44091001d3af29d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C44091001D3AF29D,
        GROUP_NAME,
        "count_rust_obigo_internetbrowser_c44091001d3af29d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c44091001d3af29d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c44091001d3af29d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c44091001d3af29d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c44091001d3af29d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c44091001d3af29d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c44091001d3af29d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c44091001d3af29d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c44091001d3af29d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c44091001d3af29d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c44091001d3af29d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c44091001d3af29d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c44091001d3af29d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c44091001d3af29d)]
    fn reference_c44091001d3af29d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c44091001d3af29d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c49c5c7b988d2b0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C49C5C7B988D2B0C, GROUP_NAME, "count_rust_s_end_c49c5c7b988d2b0c")]
    #[bench::empty(args = (0usize), setup = setup_rust_c49c5c7b988d2b0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c49c5c7b988d2b0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c49c5c7b988d2b0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c49c5c7b988d2b0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c49c5c7b988d2b0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c49c5c7b988d2b0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c49c5c7b988d2b0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c49c5c7b988d2b0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c49c5c7b988d2b0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c49c5c7b988d2b0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c49c5c7b988d2b0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c49c5c7b988d2b0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c49c5c7b988d2b0c)]
    fn rust_c49c5c7b988d2b0c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c49c5c7b988d2b0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c49c5c7b988d2b0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C49C5C7B988D2B0C,
        GROUP_NAME,
        "count_rust_s_end_c49c5c7b988d2b0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c49c5c7b988d2b0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c49c5c7b988d2b0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c49c5c7b988d2b0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c49c5c7b988d2b0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c49c5c7b988d2b0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c49c5c7b988d2b0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c49c5c7b988d2b0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c49c5c7b988d2b0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c49c5c7b988d2b0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c49c5c7b988d2b0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c49c5c7b988d2b0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c49c5c7b988d2b0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c49c5c7b988d2b0c)]
    fn reference_c49c5c7b988d2b0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c49c5c7b988d2b0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6d2915c38c179f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6D2915C38C179F7,
        GROUP_NAME,
        "count_rust_m_odfuctions_c6d2915c38c179f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6d2915c38c179f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6d2915c38c179f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6d2915c38c179f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6d2915c38c179f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6d2915c38c179f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6d2915c38c179f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6d2915c38c179f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6d2915c38c179f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6d2915c38c179f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6d2915c38c179f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6d2915c38c179f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6d2915c38c179f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6d2915c38c179f7)]
    fn rust_c6d2915c38c179f7(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6d2915c38c179f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6d2915c38c179f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6D2915C38C179F7,
        GROUP_NAME,
        "count_rust_m_odfuctions_c6d2915c38c179f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6d2915c38c179f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6d2915c38c179f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6d2915c38c179f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6d2915c38c179f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6d2915c38c179f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6d2915c38c179f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6d2915c38c179f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6d2915c38c179f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6d2915c38c179f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6d2915c38c179f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6d2915c38c179f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6d2915c38c179f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6d2915c38c179f7)]
    fn reference_c6d2915c38c179f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6d2915c38c179f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8c08547ce5295df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8C08547CE5295DF,
        GROUP_NAME,
        "count_rust_t_mrdowork_c8c08547ce5295df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8c08547ce5295df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8c08547ce5295df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8c08547ce5295df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8c08547ce5295df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8c08547ce5295df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8c08547ce5295df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8c08547ce5295df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8c08547ce5295df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8c08547ce5295df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8c08547ce5295df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8c08547ce5295df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8c08547ce5295df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8c08547ce5295df)]
    fn rust_c8c08547ce5295df(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8c08547ce5295df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8c08547ce5295df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8C08547CE5295DF,
        GROUP_NAME,
        "count_rust_t_mrdowork_c8c08547ce5295df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8c08547ce5295df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8c08547ce5295df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8c08547ce5295df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8c08547ce5295df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8c08547ce5295df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8c08547ce5295df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8c08547ce5295df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8c08547ce5295df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8c08547ce5295df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8c08547ce5295df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8c08547ce5295df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8c08547ce5295df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8c08547ce5295df)]
    fn reference_c8c08547ce5295df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8c08547ce5295df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cbf025611c99f5d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CBF025611C99F5D2,
        GROUP_NAME,
        "count_rust_replay_av_cbf025611c99f5d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cbf025611c99f5d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cbf025611c99f5d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cbf025611c99f5d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cbf025611c99f5d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cbf025611c99f5d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cbf025611c99f5d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cbf025611c99f5d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cbf025611c99f5d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cbf025611c99f5d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cbf025611c99f5d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cbf025611c99f5d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cbf025611c99f5d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cbf025611c99f5d2)]
    fn rust_cbf025611c99f5d2(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cbf025611c99f5d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cbf025611c99f5d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBF025611C99F5D2,
        GROUP_NAME,
        "count_rust_replay_av_cbf025611c99f5d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cbf025611c99f5d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cbf025611c99f5d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cbf025611c99f5d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cbf025611c99f5d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cbf025611c99f5d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cbf025611c99f5d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cbf025611c99f5d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cbf025611c99f5d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cbf025611c99f5d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cbf025611c99f5d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cbf025611c99f5d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cbf025611c99f5d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cbf025611c99f5d2)]
    fn reference_cbf025611c99f5d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cbf025611c99f5d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc2e7b2400888528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC2E7B2400888528,
        GROUP_NAME,
        "count_rust_v_112q00000000_dat_cc2e7b2400888528"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc2e7b2400888528)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc2e7b2400888528)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc2e7b2400888528)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc2e7b2400888528)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc2e7b2400888528)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc2e7b2400888528)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc2e7b2400888528)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc2e7b2400888528)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc2e7b2400888528)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc2e7b2400888528)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc2e7b2400888528)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc2e7b2400888528)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc2e7b2400888528)]
    fn rust_cc2e7b2400888528(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc2e7b2400888528"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc2e7b2400888528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC2E7B2400888528,
        GROUP_NAME,
        "count_rust_v_112q00000000_dat_cc2e7b2400888528"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc2e7b2400888528)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc2e7b2400888528)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc2e7b2400888528)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc2e7b2400888528)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc2e7b2400888528)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc2e7b2400888528)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc2e7b2400888528)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc2e7b2400888528)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc2e7b2400888528)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc2e7b2400888528)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc2e7b2400888528)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc2e7b2400888528)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc2e7b2400888528)]
    fn reference_cc2e7b2400888528(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc2e7b2400888528"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc771a182b3a6225(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC771A182B3A6225,
        GROUP_NAME,
        "count_rust_m_sc183q000_dat_cc771a182b3a6225"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc771a182b3a6225)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc771a182b3a6225)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc771a182b3a6225)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc771a182b3a6225)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc771a182b3a6225)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc771a182b3a6225)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc771a182b3a6225)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc771a182b3a6225)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc771a182b3a6225)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc771a182b3a6225)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc771a182b3a6225)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc771a182b3a6225)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc771a182b3a6225)]
    fn rust_cc771a182b3a6225(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc771a182b3a6225"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc771a182b3a6225(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC771A182B3A6225,
        GROUP_NAME,
        "count_rust_m_sc183q000_dat_cc771a182b3a6225"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc771a182b3a6225)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc771a182b3a6225)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc771a182b3a6225)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc771a182b3a6225)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc771a182b3a6225)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc771a182b3a6225)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc771a182b3a6225)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc771a182b3a6225)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc771a182b3a6225)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc771a182b3a6225)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc771a182b3a6225)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc771a182b3a6225)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc771a182b3a6225)]
    fn reference_cc771a182b3a6225(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc771a182b3a6225"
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
                criterion::BenchmarkId::new(RUST_9F106585AF2C6391.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f106585af2c6391(regime);
                    bencher.iter(|| rust_9f106585af2c6391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F106585AF2C6391.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f106585af2c6391(regime);
                    bencher.iter(|| reference_9f106585af2c6391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1817B21F804361A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1817b21f804361a(regime);
                    bencher.iter(|| rust_a1817b21f804361a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1817B21F804361A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1817b21f804361a(regime);
                    bencher.iter(|| reference_a1817b21f804361a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3CED7B013298D48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3ced7b013298d48(regime);
                    bencher.iter(|| rust_a3ced7b013298d48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3CED7B013298D48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3ced7b013298d48(regime);
                    bencher.iter(|| reference_a3ced7b013298d48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A575C5C539083156.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a575c5c539083156(regime);
                    bencher.iter(|| rust_a575c5c539083156(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A575C5C539083156.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a575c5c539083156(regime);
                    bencher.iter(|| reference_a575c5c539083156(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A68709684F89F900.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a68709684f89f900(regime);
                    bencher.iter(|| rust_a68709684f89f900(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A68709684F89F900.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a68709684f89f900(regime);
                    bencher.iter(|| reference_a68709684f89f900(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A77E80D9049C5755.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a77e80d9049c5755(regime);
                    bencher.iter(|| rust_a77e80d9049c5755(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A77E80D9049C5755.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a77e80d9049c5755(regime);
                    bencher.iter(|| reference_a77e80d9049c5755(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC5562CDCB484136.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac5562cdcb484136(regime);
                    bencher.iter(|| rust_ac5562cdcb484136(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC5562CDCB484136.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac5562cdcb484136(regime);
                    bencher.iter(|| reference_ac5562cdcb484136(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC932F59FD56BF72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac932f59fd56bf72(regime);
                    bencher.iter(|| rust_ac932f59fd56bf72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC932F59FD56BF72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac932f59fd56bf72(regime);
                    bencher.iter(|| reference_ac932f59fd56bf72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACCA18B33EF221F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acca18b33ef221f7(regime);
                    bencher.iter(|| rust_acca18b33ef221f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACCA18B33EF221F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acca18b33ef221f7(regime);
                    bencher.iter(|| reference_acca18b33ef221f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE20FB4D1620D80B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae20fb4d1620d80b(regime);
                    bencher.iter(|| rust_ae20fb4d1620d80b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE20FB4D1620D80B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae20fb4d1620d80b(regime);
                    bencher.iter(|| reference_ae20fb4d1620d80b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B02E9008ED22426C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b02e9008ed22426c(regime);
                    bencher.iter(|| rust_b02e9008ed22426c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B02E9008ED22426C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b02e9008ed22426c(regime);
                    bencher.iter(|| reference_b02e9008ed22426c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B25B43A94A0AB245.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b25b43a94a0ab245(regime);
                    bencher.iter(|| rust_b25b43a94a0ab245(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B25B43A94A0AB245.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b25b43a94a0ab245(regime);
                    bencher.iter(|| reference_b25b43a94a0ab245(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4291C59C8E1CD6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4291c59c8e1cd6d(regime);
                    bencher.iter(|| rust_b4291c59c8e1cd6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4291C59C8E1CD6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4291c59c8e1cd6d(regime);
                    bencher.iter(|| reference_b4291c59c8e1cd6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4854700B5CA5B17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4854700b5ca5b17(regime);
                    bencher.iter(|| rust_b4854700b5ca5b17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4854700B5CA5B17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4854700b5ca5b17(regime);
                    bencher.iter(|| reference_b4854700b5ca5b17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B585769E48945EDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b585769e48945edd(regime);
                    bencher.iter(|| rust_b585769e48945edd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B585769E48945EDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b585769e48945edd(regime);
                    bencher.iter(|| reference_b585769e48945edd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B63ED20DC9FF2B3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b63ed20dc9ff2b3e(regime);
                    bencher.iter(|| rust_b63ed20dc9ff2b3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B63ED20DC9FF2B3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b63ed20dc9ff2b3e(regime);
                    bencher.iter(|| reference_b63ed20dc9ff2b3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6C53D017B9B2961.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6c53d017b9b2961(regime);
                    bencher.iter(|| rust_b6c53d017b9b2961(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6C53D017B9B2961.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6c53d017b9b2961(regime);
                    bencher.iter(|| reference_b6c53d017b9b2961(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B82CDF1D15319A91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b82cdf1d15319a91(regime);
                    bencher.iter(|| rust_b82cdf1d15319a91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B82CDF1D15319A91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b82cdf1d15319a91(regime);
                    bencher.iter(|| reference_b82cdf1d15319a91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B98C0CDCF156EDC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b98c0cdcf156edc2(regime);
                    bencher.iter(|| rust_b98c0cdcf156edc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B98C0CDCF156EDC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b98c0cdcf156edc2(regime);
                    bencher.iter(|| reference_b98c0cdcf156edc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCD5064111A195A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcd5064111a195a0(regime);
                    bencher.iter(|| rust_bcd5064111a195a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCD5064111A195A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcd5064111a195a0(regime);
                    bencher.iter(|| reference_bcd5064111a195a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD33CE4111F1CAFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd33ce4111f1cafc(regime);
                    bencher.iter(|| rust_bd33ce4111f1cafc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD33CE4111F1CAFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd33ce4111f1cafc(regime);
                    bencher.iter(|| reference_bd33ce4111f1cafc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF3E8D761745F8EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf3e8d761745f8ea(regime);
                    bencher.iter(|| rust_bf3e8d761745f8ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF3E8D761745F8EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf3e8d761745f8ea(regime);
                    bencher.iter(|| reference_bf3e8d761745f8ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF459C10E0ABA088.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf459c10e0aba088(regime);
                    bencher.iter(|| rust_bf459c10e0aba088(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF459C10E0ABA088.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf459c10e0aba088(regime);
                    bencher.iter(|| reference_bf459c10e0aba088(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C198BF61DAB157CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c198bf61dab157cc(regime);
                    bencher.iter(|| rust_c198bf61dab157cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C198BF61DAB157CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c198bf61dab157cc(regime);
                    bencher.iter(|| reference_c198bf61dab157cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C38E35D44C4F3365.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c38e35d44c4f3365(regime);
                    bencher.iter(|| rust_c38e35d44c4f3365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C38E35D44C4F3365.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c38e35d44c4f3365(regime);
                    bencher.iter(|| reference_c38e35d44c4f3365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C44091001D3AF29D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c44091001d3af29d(regime);
                    bencher.iter(|| rust_c44091001d3af29d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C44091001D3AF29D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c44091001d3af29d(regime);
                    bencher.iter(|| reference_c44091001d3af29d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C49C5C7B988D2B0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c49c5c7b988d2b0c(regime);
                    bencher.iter(|| rust_c49c5c7b988d2b0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C49C5C7B988D2B0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c49c5c7b988d2b0c(regime);
                    bencher.iter(|| reference_c49c5c7b988d2b0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6D2915C38C179F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6d2915c38c179f7(regime);
                    bencher.iter(|| rust_c6d2915c38c179f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6D2915C38C179F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6d2915c38c179f7(regime);
                    bencher.iter(|| reference_c6d2915c38c179f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8C08547CE5295DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8c08547ce5295df(regime);
                    bencher.iter(|| rust_c8c08547ce5295df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8C08547CE5295DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8c08547ce5295df(regime);
                    bencher.iter(|| reference_c8c08547ce5295df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBF025611C99F5D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cbf025611c99f5d2(regime);
                    bencher.iter(|| rust_cbf025611c99f5d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBF025611C99F5D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cbf025611c99f5d2(regime);
                    bencher.iter(|| reference_cbf025611c99f5d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC2E7B2400888528.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc2e7b2400888528(regime);
                    bencher.iter(|| rust_cc2e7b2400888528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC2E7B2400888528.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc2e7b2400888528(regime);
                    bencher.iter(|| reference_cc2e7b2400888528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC771A182B3A6225.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc771a182b3a6225(regime);
                    bencher.iter(|| rust_cc771a182b3a6225(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC771A182B3A6225.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc771a182b3a6225(regime);
                    bencher.iter(|| reference_cc771a182b3a6225(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_9F106585AF2C6391 , REFERENCE_9F106585AF2C6391 , RUST_A1817B21F804361A , REFERENCE_A1817B21F804361A , RUST_A3CED7B013298D48 , REFERENCE_A3CED7B013298D48 , RUST_A575C5C539083156 , REFERENCE_A575C5C539083156 , RUST_A68709684F89F900 , REFERENCE_A68709684F89F900 , RUST_A77E80D9049C5755 , REFERENCE_A77E80D9049C5755 , RUST_AC5562CDCB484136 , REFERENCE_AC5562CDCB484136 , RUST_AC932F59FD56BF72 , REFERENCE_AC932F59FD56BF72 , RUST_ACCA18B33EF221F7 , REFERENCE_ACCA18B33EF221F7 , RUST_AE20FB4D1620D80B , REFERENCE_AE20FB4D1620D80B , RUST_B02E9008ED22426C , REFERENCE_B02E9008ED22426C , RUST_B25B43A94A0AB245 , REFERENCE_B25B43A94A0AB245 , RUST_B4291C59C8E1CD6D , REFERENCE_B4291C59C8E1CD6D , RUST_B4854700B5CA5B17 , REFERENCE_B4854700B5CA5B17 , RUST_B585769E48945EDD , REFERENCE_B585769E48945EDD , RUST_B63ED20DC9FF2B3E , REFERENCE_B63ED20DC9FF2B3E , RUST_B6C53D017B9B2961 , REFERENCE_B6C53D017B9B2961 , RUST_B82CDF1D15319A91 , REFERENCE_B82CDF1D15319A91 , RUST_B98C0CDCF156EDC2 , REFERENCE_B98C0CDCF156EDC2 , RUST_BCD5064111A195A0 , REFERENCE_BCD5064111A195A0 , RUST_BD33CE4111F1CAFC , REFERENCE_BD33CE4111F1CAFC , RUST_BF3E8D761745F8EA , REFERENCE_BF3E8D761745F8EA , RUST_BF459C10E0ABA088 , REFERENCE_BF459C10E0ABA088 , RUST_C198BF61DAB157CC , REFERENCE_C198BF61DAB157CC , RUST_C38E35D44C4F3365 , REFERENCE_C38E35D44C4F3365 , RUST_C44091001D3AF29D , REFERENCE_C44091001D3AF29D , RUST_C49C5C7B988D2B0C , REFERENCE_C49C5C7B988D2B0C , RUST_C6D2915C38C179F7 , REFERENCE_C6D2915C38C179F7 , RUST_C8C08547CE5295DF , REFERENCE_C8C08547CE5295DF , RUST_CBF025611C99F5D2 , REFERENCE_CBF025611C99F5D2 , RUST_CC2E7B2400888528 , REFERENCE_CC2E7B2400888528 , RUST_CC771A182B3A6225 , REFERENCE_CC771A182B3A6225] , } , } ,);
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
