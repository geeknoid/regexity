//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_capture_ascii_003";
regexity::regex!(
    Native0,
    "(P)lease insert a disk in drive A:",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(P)lease insert a disk in drive A:", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(#)BOT#SvrUninstall", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(#)BOT#SvrUninstall", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(S)creenShort Recording", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(S)creenShort Recording", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(U)pdTimer", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(U)pdTimer", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(U)nitKeylogger", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(U)nitKeylogger", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(U)nitCryptString", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(U)nitCryptString", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(m)odLaunchWeb", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(m)odLaunchWeb", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(t)mrAudio", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(t)mrAudio", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(m)odTorrentSeed", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(m)odTorrentSeed", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(#)BOT#VisitUrl", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(#)BOT#VisitUrl", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(m)odAudio", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(m)odAudio", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(U)nActiveOfflineKeylogger", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(U)nActiveOfflineKeylogger", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(f)ully operational", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(f)ully operational", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(O)RIGIN URL,ACTION URL,USERNAME FIELD,PASSWORD FIELD,USERNAME,PASSWORD,TIMESTAMP",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(O)RIGIN URL,ACTION URL,USERNAME FIELD,PASSWORD FIELD,USERNAME,PASSWORD,TIMESTAMP",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(R)unning in background", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(R)unning in background", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(t)mrPersistant", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(t)mrPersistant", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(m)odBtKiller", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(m)odBtKiller", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(m)odPWs", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(m)odPWs", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(U)nitConfigs", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(U)nitConfigs", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(t)mrAnslut", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(t)mrAnslut", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(A)ctiveOnlineKeylogger", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(A)ctiveOnlineKeylogger", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(Android) Eclair", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(Android) Eclair", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(N)ot sure what's happening", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(N)ot sure what's happening", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(#)BOT#OpenUrl", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(#)BOT#OpenUrl", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(U)nitInstallServer", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(U)nitInstallServer", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(O)wning PCI bus", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(O)wning PCI bus", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(D)DOSSYNFLOOD", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(D)DOSSYNFLOOD", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(Android) Froyo", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(Android) Froyo", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(A)ctiveOfflineKeylogger", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(A)ctiveOfflineKeylogger", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(#)BOT#Ping", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(#)BOT#Ping", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(I)\\'m going to start it", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(I)\\'m going to start it", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(t)mrScreenshot", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(t)mrScreenshot", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2081usize,
        id: "5bac0dd841cd6a2b",
        pattern: "(P)lease insert a disk in drive A:",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 511usize,
        id: "5ce53881c16df04c",
        pattern: "(#)BOT#SvrUninstall",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 2138usize,
        id: "5d6a49c09f83afaf",
        pattern: "(S)creenShort Recording",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 2217usize,
        id: "5e8aa722e40a6b56",
        pattern: "(U)pdTimer",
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
        index: 2215usize,
        id: "621f542801e28ea3",
        pattern: "(U)nitKeylogger",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Xtreme.yar",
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
        index: 2210usize,
        id: "6250b8ecb20fe799",
        pattern: "(U)nitCryptString",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Xtreme.yar",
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
        index: 3132usize,
        id: "632b3d7aa7cc9afd",
        pattern: "(m)odLaunchWeb",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 3198usize,
        id: "63341adc0bf7c24b",
        pattern: "(t)mrAudio",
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
        index: 3142usize,
        id: "644188a97ae356c5",
        pattern: "(m)odTorrentSeed",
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
        index: 514usize,
        id: "66cf8c21f7b949e5",
        pattern: "(#)BOT#VisitUrl",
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
        index: 3123usize,
        id: "68b05e27d430b0b8",
        pattern: "(m)odAudio",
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
        index: 2206usize,
        id: "6c611029523ab7d1",
        pattern: "(U)nActiveOfflineKeylogger",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 3054usize,
        id: "6caa2ee785cd38f4",
        pattern: "(f)ully operational",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 2053usize,
        id: "6cb6221906105030",
        pattern: "(O)RIGIN URL,ACTION URL,USERNAME FIELD,PASSWORD FIELD,USERNAME,PASSWORD,TIMESTAMP",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 2122usize,
        id: "6fd019a1c95522c6",
        pattern: "(R)unning in background",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 3211usize,
        id: "742ff4d8c485fa1e",
        pattern: "(t)mrPersistant",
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
        index: 3124usize,
        id: "76b108a10ea1f407",
        pattern: "(m)odBtKiller",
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
        index: 3134usize,
        id: "792320918278134c",
        pattern: "(m)odPWs",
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
        index: 2209usize,
        id: "7a1ec120d5aa2efb",
        pattern: "(U)nitConfigs",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Xtreme.yar",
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
        index: 3197usize,
        id: "7b342f17428e6832",
        pattern: "(t)mrAnslut",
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
        index: 1793usize,
        id: "7f4312ca48e6dca2",
        pattern: "(A)ctiveOnlineKeylogger",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 1822usize,
        id: "8169debd2189c093",
        pattern: "(Android) Eclair",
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
        index: 2037usize,
        id: "8214a91e32533ace",
        pattern: "(N)ot sure what's happening",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 508usize,
        id: "836dea25250669ea",
        pattern: "(#)BOT#OpenUrl",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 2214usize,
        id: "891c81c5cda93c1c",
        pattern: "(U)nitInstallServer",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Xtreme.yar",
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
        index: 2055usize,
        id: "8962527d24551984",
        pattern: "(O)wning PCI bus",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 1908usize,
        id: "8de329c926fe39a8",
        pattern: "(D)DOSSYNFLOOD",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 1823usize,
        id: "8fdacec41f203538",
        pattern: "(Android) Froyo",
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
        index: 1792usize,
        id: "9099e1404970f9ee",
        pattern: "(A)ctiveOfflineKeylogger",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 509usize,
        id: "93c958034b3e60b9",
        pattern: "(#)BOT#Ping",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 1983usize,
        id: "94caaea40a2309c7",
        pattern: "(I)\\'m going to start it",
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
        index: 3212usize,
        id: "9cfe70ad47a6eae3",
        pattern: "(t)mrScreenshot",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
    fn setup_rust_5bac0dd841cd6a2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BAC0DD841CD6A2B,
        GROUP_NAME,
        "count_rust_p_lease_insert_a_5bac0dd841cd6a2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bac0dd841cd6a2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bac0dd841cd6a2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bac0dd841cd6a2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bac0dd841cd6a2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bac0dd841cd6a2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bac0dd841cd6a2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bac0dd841cd6a2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bac0dd841cd6a2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bac0dd841cd6a2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bac0dd841cd6a2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bac0dd841cd6a2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bac0dd841cd6a2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bac0dd841cd6a2b)]
    fn rust_5bac0dd841cd6a2b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bac0dd841cd6a2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bac0dd841cd6a2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BAC0DD841CD6A2B,
        GROUP_NAME,
        "count_rust_p_lease_insert_a_5bac0dd841cd6a2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bac0dd841cd6a2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bac0dd841cd6a2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bac0dd841cd6a2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bac0dd841cd6a2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bac0dd841cd6a2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bac0dd841cd6a2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bac0dd841cd6a2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bac0dd841cd6a2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bac0dd841cd6a2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bac0dd841cd6a2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bac0dd841cd6a2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bac0dd841cd6a2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bac0dd841cd6a2b)]
    fn reference_5bac0dd841cd6a2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bac0dd841cd6a2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ce53881c16df04c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CE53881C16DF04C,
        GROUP_NAME,
        "count_rust_bot_svruninstall_5ce53881c16df04c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ce53881c16df04c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ce53881c16df04c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ce53881c16df04c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ce53881c16df04c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ce53881c16df04c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ce53881c16df04c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ce53881c16df04c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ce53881c16df04c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ce53881c16df04c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ce53881c16df04c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ce53881c16df04c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ce53881c16df04c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ce53881c16df04c)]
    fn rust_5ce53881c16df04c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ce53881c16df04c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ce53881c16df04c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CE53881C16DF04C,
        GROUP_NAME,
        "count_rust_bot_svruninstall_5ce53881c16df04c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ce53881c16df04c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ce53881c16df04c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ce53881c16df04c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ce53881c16df04c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ce53881c16df04c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ce53881c16df04c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ce53881c16df04c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ce53881c16df04c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ce53881c16df04c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ce53881c16df04c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ce53881c16df04c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ce53881c16df04c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ce53881c16df04c)]
    fn reference_5ce53881c16df04c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ce53881c16df04c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d6a49c09f83afaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D6A49C09F83AFAF,
        GROUP_NAME,
        "count_rust_s_creenshort_recording_5d6a49c09f83afaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d6a49c09f83afaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d6a49c09f83afaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d6a49c09f83afaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d6a49c09f83afaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d6a49c09f83afaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d6a49c09f83afaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d6a49c09f83afaf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d6a49c09f83afaf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d6a49c09f83afaf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d6a49c09f83afaf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d6a49c09f83afaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d6a49c09f83afaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d6a49c09f83afaf)]
    fn rust_5d6a49c09f83afaf(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d6a49c09f83afaf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d6a49c09f83afaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D6A49C09F83AFAF,
        GROUP_NAME,
        "count_rust_s_creenshort_recording_5d6a49c09f83afaf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d6a49c09f83afaf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d6a49c09f83afaf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d6a49c09f83afaf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d6a49c09f83afaf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d6a49c09f83afaf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d6a49c09f83afaf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d6a49c09f83afaf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d6a49c09f83afaf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d6a49c09f83afaf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d6a49c09f83afaf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d6a49c09f83afaf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d6a49c09f83afaf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d6a49c09f83afaf)]
    fn reference_5d6a49c09f83afaf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d6a49c09f83afaf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e8aa722e40a6b56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E8AA722E40A6B56,
        GROUP_NAME,
        "count_rust_u_pdtimer_5e8aa722e40a6b56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e8aa722e40a6b56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e8aa722e40a6b56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e8aa722e40a6b56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e8aa722e40a6b56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e8aa722e40a6b56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e8aa722e40a6b56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e8aa722e40a6b56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e8aa722e40a6b56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e8aa722e40a6b56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e8aa722e40a6b56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e8aa722e40a6b56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e8aa722e40a6b56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e8aa722e40a6b56)]
    fn rust_5e8aa722e40a6b56(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e8aa722e40a6b56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e8aa722e40a6b56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E8AA722E40A6B56,
        GROUP_NAME,
        "count_rust_u_pdtimer_5e8aa722e40a6b56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e8aa722e40a6b56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e8aa722e40a6b56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e8aa722e40a6b56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e8aa722e40a6b56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e8aa722e40a6b56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e8aa722e40a6b56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e8aa722e40a6b56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e8aa722e40a6b56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e8aa722e40a6b56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e8aa722e40a6b56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e8aa722e40a6b56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e8aa722e40a6b56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e8aa722e40a6b56)]
    fn reference_5e8aa722e40a6b56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e8aa722e40a6b56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_621f542801e28ea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_621F542801E28EA3,
        GROUP_NAME,
        "count_rust_u_nitkeylogger_621f542801e28ea3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_621f542801e28ea3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_621f542801e28ea3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_621f542801e28ea3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_621f542801e28ea3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_621f542801e28ea3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_621f542801e28ea3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_621f542801e28ea3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_621f542801e28ea3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_621f542801e28ea3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_621f542801e28ea3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_621f542801e28ea3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_621f542801e28ea3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_621f542801e28ea3)]
    fn rust_621f542801e28ea3(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_621f542801e28ea3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_621f542801e28ea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_621F542801E28EA3,
        GROUP_NAME,
        "count_rust_u_nitkeylogger_621f542801e28ea3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_621f542801e28ea3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_621f542801e28ea3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_621f542801e28ea3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_621f542801e28ea3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_621f542801e28ea3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_621f542801e28ea3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_621f542801e28ea3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_621f542801e28ea3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_621f542801e28ea3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_621f542801e28ea3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_621f542801e28ea3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_621f542801e28ea3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_621f542801e28ea3)]
    fn reference_621f542801e28ea3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_621f542801e28ea3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6250b8ecb20fe799(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6250B8ECB20FE799,
        GROUP_NAME,
        "count_rust_u_nitcryptstring_6250b8ecb20fe799"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6250b8ecb20fe799)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6250b8ecb20fe799)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6250b8ecb20fe799)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6250b8ecb20fe799)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6250b8ecb20fe799)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6250b8ecb20fe799)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6250b8ecb20fe799)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6250b8ecb20fe799)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6250b8ecb20fe799)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6250b8ecb20fe799)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6250b8ecb20fe799)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6250b8ecb20fe799)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6250b8ecb20fe799)]
    fn rust_6250b8ecb20fe799(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6250b8ecb20fe799"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6250b8ecb20fe799(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6250B8ECB20FE799,
        GROUP_NAME,
        "count_rust_u_nitcryptstring_6250b8ecb20fe799"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6250b8ecb20fe799)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6250b8ecb20fe799)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6250b8ecb20fe799)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6250b8ecb20fe799)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6250b8ecb20fe799)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6250b8ecb20fe799)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6250b8ecb20fe799)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6250b8ecb20fe799)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6250b8ecb20fe799)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6250b8ecb20fe799)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6250b8ecb20fe799)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6250b8ecb20fe799)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6250b8ecb20fe799)]
    fn reference_6250b8ecb20fe799(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6250b8ecb20fe799"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_632b3d7aa7cc9afd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_632B3D7AA7CC9AFD,
        GROUP_NAME,
        "count_rust_m_odlaunchweb_632b3d7aa7cc9afd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_632b3d7aa7cc9afd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_632b3d7aa7cc9afd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_632b3d7aa7cc9afd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_632b3d7aa7cc9afd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_632b3d7aa7cc9afd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_632b3d7aa7cc9afd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_632b3d7aa7cc9afd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_632b3d7aa7cc9afd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_632b3d7aa7cc9afd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_632b3d7aa7cc9afd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_632b3d7aa7cc9afd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_632b3d7aa7cc9afd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_632b3d7aa7cc9afd)]
    fn rust_632b3d7aa7cc9afd(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_632b3d7aa7cc9afd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_632b3d7aa7cc9afd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_632B3D7AA7CC9AFD,
        GROUP_NAME,
        "count_rust_m_odlaunchweb_632b3d7aa7cc9afd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_632b3d7aa7cc9afd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_632b3d7aa7cc9afd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_632b3d7aa7cc9afd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_632b3d7aa7cc9afd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_632b3d7aa7cc9afd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_632b3d7aa7cc9afd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_632b3d7aa7cc9afd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_632b3d7aa7cc9afd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_632b3d7aa7cc9afd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_632b3d7aa7cc9afd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_632b3d7aa7cc9afd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_632b3d7aa7cc9afd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_632b3d7aa7cc9afd)]
    fn reference_632b3d7aa7cc9afd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_632b3d7aa7cc9afd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63341adc0bf7c24b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63341ADC0BF7C24B,
        GROUP_NAME,
        "count_rust_t_mraudio_63341adc0bf7c24b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63341adc0bf7c24b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63341adc0bf7c24b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63341adc0bf7c24b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63341adc0bf7c24b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63341adc0bf7c24b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63341adc0bf7c24b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63341adc0bf7c24b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63341adc0bf7c24b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63341adc0bf7c24b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63341adc0bf7c24b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63341adc0bf7c24b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63341adc0bf7c24b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63341adc0bf7c24b)]
    fn rust_63341adc0bf7c24b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63341adc0bf7c24b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63341adc0bf7c24b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63341ADC0BF7C24B,
        GROUP_NAME,
        "count_rust_t_mraudio_63341adc0bf7c24b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63341adc0bf7c24b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63341adc0bf7c24b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63341adc0bf7c24b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63341adc0bf7c24b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63341adc0bf7c24b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63341adc0bf7c24b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63341adc0bf7c24b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63341adc0bf7c24b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63341adc0bf7c24b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63341adc0bf7c24b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63341adc0bf7c24b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63341adc0bf7c24b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63341adc0bf7c24b)]
    fn reference_63341adc0bf7c24b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63341adc0bf7c24b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_644188a97ae356c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_644188A97AE356C5,
        GROUP_NAME,
        "count_rust_m_odtorrentseed_644188a97ae356c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_644188a97ae356c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_644188a97ae356c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_644188a97ae356c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_644188a97ae356c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_644188a97ae356c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_644188a97ae356c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_644188a97ae356c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_644188a97ae356c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_644188a97ae356c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_644188a97ae356c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_644188a97ae356c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_644188a97ae356c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_644188a97ae356c5)]
    fn rust_644188a97ae356c5(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_644188a97ae356c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_644188a97ae356c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_644188A97AE356C5,
        GROUP_NAME,
        "count_rust_m_odtorrentseed_644188a97ae356c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_644188a97ae356c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_644188a97ae356c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_644188a97ae356c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_644188a97ae356c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_644188a97ae356c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_644188a97ae356c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_644188a97ae356c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_644188a97ae356c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_644188a97ae356c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_644188a97ae356c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_644188a97ae356c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_644188a97ae356c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_644188a97ae356c5)]
    fn reference_644188a97ae356c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_644188a97ae356c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66cf8c21f7b949e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66CF8C21F7B949E5,
        GROUP_NAME,
        "count_rust_bot_visiturl_66cf8c21f7b949e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66cf8c21f7b949e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66cf8c21f7b949e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66cf8c21f7b949e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66cf8c21f7b949e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66cf8c21f7b949e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66cf8c21f7b949e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66cf8c21f7b949e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66cf8c21f7b949e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66cf8c21f7b949e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66cf8c21f7b949e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66cf8c21f7b949e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66cf8c21f7b949e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66cf8c21f7b949e5)]
    fn rust_66cf8c21f7b949e5(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66cf8c21f7b949e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66cf8c21f7b949e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66CF8C21F7B949E5,
        GROUP_NAME,
        "count_rust_bot_visiturl_66cf8c21f7b949e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66cf8c21f7b949e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66cf8c21f7b949e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66cf8c21f7b949e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66cf8c21f7b949e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66cf8c21f7b949e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66cf8c21f7b949e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66cf8c21f7b949e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66cf8c21f7b949e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66cf8c21f7b949e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66cf8c21f7b949e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66cf8c21f7b949e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66cf8c21f7b949e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66cf8c21f7b949e5)]
    fn reference_66cf8c21f7b949e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66cf8c21f7b949e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68b05e27d430b0b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68B05E27D430B0B8,
        GROUP_NAME,
        "count_rust_m_odaudio_68b05e27d430b0b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68b05e27d430b0b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68b05e27d430b0b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68b05e27d430b0b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68b05e27d430b0b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68b05e27d430b0b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68b05e27d430b0b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68b05e27d430b0b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68b05e27d430b0b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68b05e27d430b0b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68b05e27d430b0b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68b05e27d430b0b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68b05e27d430b0b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68b05e27d430b0b8)]
    fn rust_68b05e27d430b0b8(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68b05e27d430b0b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68b05e27d430b0b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68B05E27D430B0B8,
        GROUP_NAME,
        "count_rust_m_odaudio_68b05e27d430b0b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68b05e27d430b0b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68b05e27d430b0b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68b05e27d430b0b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68b05e27d430b0b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68b05e27d430b0b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68b05e27d430b0b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68b05e27d430b0b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68b05e27d430b0b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68b05e27d430b0b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68b05e27d430b0b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68b05e27d430b0b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68b05e27d430b0b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68b05e27d430b0b8)]
    fn reference_68b05e27d430b0b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68b05e27d430b0b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c611029523ab7d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C611029523AB7D1,
        GROUP_NAME,
        "count_rust_u_nactiveofflinekeylogger_6c611029523ab7d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c611029523ab7d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c611029523ab7d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c611029523ab7d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c611029523ab7d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c611029523ab7d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c611029523ab7d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c611029523ab7d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c611029523ab7d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c611029523ab7d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c611029523ab7d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c611029523ab7d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c611029523ab7d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c611029523ab7d1)]
    fn rust_6c611029523ab7d1(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c611029523ab7d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c611029523ab7d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C611029523AB7D1,
        GROUP_NAME,
        "count_rust_u_nactiveofflinekeylogger_6c611029523ab7d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c611029523ab7d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c611029523ab7d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c611029523ab7d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c611029523ab7d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c611029523ab7d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c611029523ab7d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c611029523ab7d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c611029523ab7d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c611029523ab7d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c611029523ab7d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c611029523ab7d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c611029523ab7d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c611029523ab7d1)]
    fn reference_6c611029523ab7d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c611029523ab7d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6caa2ee785cd38f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CAA2EE785CD38F4,
        GROUP_NAME,
        "count_rust_f_ully_operational_6caa2ee785cd38f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6caa2ee785cd38f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6caa2ee785cd38f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6caa2ee785cd38f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6caa2ee785cd38f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6caa2ee785cd38f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6caa2ee785cd38f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6caa2ee785cd38f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6caa2ee785cd38f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6caa2ee785cd38f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6caa2ee785cd38f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6caa2ee785cd38f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6caa2ee785cd38f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6caa2ee785cd38f4)]
    fn rust_6caa2ee785cd38f4(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6caa2ee785cd38f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6caa2ee785cd38f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CAA2EE785CD38F4,
        GROUP_NAME,
        "count_rust_f_ully_operational_6caa2ee785cd38f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6caa2ee785cd38f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6caa2ee785cd38f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6caa2ee785cd38f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6caa2ee785cd38f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6caa2ee785cd38f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6caa2ee785cd38f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6caa2ee785cd38f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6caa2ee785cd38f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6caa2ee785cd38f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6caa2ee785cd38f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6caa2ee785cd38f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6caa2ee785cd38f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6caa2ee785cd38f4)]
    fn reference_6caa2ee785cd38f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6caa2ee785cd38f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6cb6221906105030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CB6221906105030,
        GROUP_NAME,
        "count_rust_o_rigin_url_action_6cb6221906105030"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6cb6221906105030)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6cb6221906105030)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6cb6221906105030)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6cb6221906105030)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6cb6221906105030)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6cb6221906105030)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6cb6221906105030)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6cb6221906105030)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6cb6221906105030)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6cb6221906105030)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6cb6221906105030)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6cb6221906105030)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6cb6221906105030)]
    fn rust_6cb6221906105030(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6cb6221906105030"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6cb6221906105030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CB6221906105030,
        GROUP_NAME,
        "count_rust_o_rigin_url_action_6cb6221906105030"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6cb6221906105030)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6cb6221906105030)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6cb6221906105030)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6cb6221906105030)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6cb6221906105030)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6cb6221906105030)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6cb6221906105030)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6cb6221906105030)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6cb6221906105030)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6cb6221906105030)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6cb6221906105030)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6cb6221906105030)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6cb6221906105030)]
    fn reference_6cb6221906105030(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6cb6221906105030"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fd019a1c95522c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FD019A1C95522C6,
        GROUP_NAME,
        "count_rust_r_unning_in_background_6fd019a1c95522c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fd019a1c95522c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fd019a1c95522c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fd019a1c95522c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fd019a1c95522c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fd019a1c95522c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fd019a1c95522c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fd019a1c95522c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fd019a1c95522c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fd019a1c95522c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fd019a1c95522c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fd019a1c95522c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fd019a1c95522c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fd019a1c95522c6)]
    fn rust_6fd019a1c95522c6(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fd019a1c95522c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fd019a1c95522c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FD019A1C95522C6,
        GROUP_NAME,
        "count_rust_r_unning_in_background_6fd019a1c95522c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fd019a1c95522c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fd019a1c95522c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fd019a1c95522c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fd019a1c95522c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fd019a1c95522c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fd019a1c95522c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fd019a1c95522c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fd019a1c95522c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fd019a1c95522c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fd019a1c95522c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fd019a1c95522c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fd019a1c95522c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fd019a1c95522c6)]
    fn reference_6fd019a1c95522c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fd019a1c95522c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_742ff4d8c485fa1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_742FF4D8C485FA1E,
        GROUP_NAME,
        "count_rust_t_mrpersistant_742ff4d8c485fa1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_742ff4d8c485fa1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_742ff4d8c485fa1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_742ff4d8c485fa1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_742ff4d8c485fa1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_742ff4d8c485fa1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_742ff4d8c485fa1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_742ff4d8c485fa1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_742ff4d8c485fa1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_742ff4d8c485fa1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_742ff4d8c485fa1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_742ff4d8c485fa1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_742ff4d8c485fa1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_742ff4d8c485fa1e)]
    fn rust_742ff4d8c485fa1e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_742ff4d8c485fa1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_742ff4d8c485fa1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_742FF4D8C485FA1E,
        GROUP_NAME,
        "count_rust_t_mrpersistant_742ff4d8c485fa1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_742ff4d8c485fa1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_742ff4d8c485fa1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_742ff4d8c485fa1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_742ff4d8c485fa1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_742ff4d8c485fa1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_742ff4d8c485fa1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_742ff4d8c485fa1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_742ff4d8c485fa1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_742ff4d8c485fa1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_742ff4d8c485fa1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_742ff4d8c485fa1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_742ff4d8c485fa1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_742ff4d8c485fa1e)]
    fn reference_742ff4d8c485fa1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_742ff4d8c485fa1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76b108a10ea1f407(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76B108A10EA1F407,
        GROUP_NAME,
        "count_rust_m_odbtkiller_76b108a10ea1f407"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76b108a10ea1f407)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76b108a10ea1f407)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76b108a10ea1f407)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76b108a10ea1f407)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76b108a10ea1f407)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76b108a10ea1f407)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76b108a10ea1f407)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76b108a10ea1f407)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76b108a10ea1f407)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76b108a10ea1f407)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76b108a10ea1f407)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76b108a10ea1f407)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76b108a10ea1f407)]
    fn rust_76b108a10ea1f407(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76b108a10ea1f407"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76b108a10ea1f407(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76B108A10EA1F407,
        GROUP_NAME,
        "count_rust_m_odbtkiller_76b108a10ea1f407"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76b108a10ea1f407)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76b108a10ea1f407)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76b108a10ea1f407)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76b108a10ea1f407)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76b108a10ea1f407)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76b108a10ea1f407)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76b108a10ea1f407)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76b108a10ea1f407)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76b108a10ea1f407)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76b108a10ea1f407)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76b108a10ea1f407)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76b108a10ea1f407)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76b108a10ea1f407)]
    fn reference_76b108a10ea1f407(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76b108a10ea1f407"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_792320918278134c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_792320918278134C,
        GROUP_NAME,
        "count_rust_m_odpws_792320918278134c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_792320918278134c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_792320918278134c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_792320918278134c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_792320918278134c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_792320918278134c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_792320918278134c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_792320918278134c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_792320918278134c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_792320918278134c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_792320918278134c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_792320918278134c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_792320918278134c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_792320918278134c)]
    fn rust_792320918278134c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_792320918278134c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_792320918278134c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_792320918278134C,
        GROUP_NAME,
        "count_rust_m_odpws_792320918278134c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_792320918278134c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_792320918278134c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_792320918278134c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_792320918278134c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_792320918278134c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_792320918278134c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_792320918278134c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_792320918278134c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_792320918278134c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_792320918278134c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_792320918278134c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_792320918278134c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_792320918278134c)]
    fn reference_792320918278134c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_792320918278134c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a1ec120d5aa2efb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A1EC120D5AA2EFB,
        GROUP_NAME,
        "count_rust_u_nitconfigs_7a1ec120d5aa2efb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a1ec120d5aa2efb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a1ec120d5aa2efb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a1ec120d5aa2efb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a1ec120d5aa2efb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a1ec120d5aa2efb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a1ec120d5aa2efb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a1ec120d5aa2efb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a1ec120d5aa2efb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a1ec120d5aa2efb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a1ec120d5aa2efb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a1ec120d5aa2efb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a1ec120d5aa2efb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a1ec120d5aa2efb)]
    fn rust_7a1ec120d5aa2efb(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a1ec120d5aa2efb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a1ec120d5aa2efb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A1EC120D5AA2EFB,
        GROUP_NAME,
        "count_rust_u_nitconfigs_7a1ec120d5aa2efb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a1ec120d5aa2efb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a1ec120d5aa2efb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a1ec120d5aa2efb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a1ec120d5aa2efb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a1ec120d5aa2efb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a1ec120d5aa2efb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a1ec120d5aa2efb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a1ec120d5aa2efb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a1ec120d5aa2efb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a1ec120d5aa2efb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a1ec120d5aa2efb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a1ec120d5aa2efb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a1ec120d5aa2efb)]
    fn reference_7a1ec120d5aa2efb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a1ec120d5aa2efb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b342f17428e6832(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B342F17428E6832,
        GROUP_NAME,
        "count_rust_t_mranslut_7b342f17428e6832"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b342f17428e6832)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b342f17428e6832)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b342f17428e6832)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b342f17428e6832)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b342f17428e6832)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b342f17428e6832)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b342f17428e6832)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b342f17428e6832)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b342f17428e6832)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b342f17428e6832)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b342f17428e6832)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b342f17428e6832)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b342f17428e6832)]
    fn rust_7b342f17428e6832(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b342f17428e6832"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b342f17428e6832(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B342F17428E6832,
        GROUP_NAME,
        "count_rust_t_mranslut_7b342f17428e6832"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b342f17428e6832)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b342f17428e6832)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b342f17428e6832)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b342f17428e6832)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b342f17428e6832)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b342f17428e6832)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b342f17428e6832)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b342f17428e6832)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b342f17428e6832)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b342f17428e6832)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b342f17428e6832)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b342f17428e6832)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b342f17428e6832)]
    fn reference_7b342f17428e6832(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b342f17428e6832"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f4312ca48e6dca2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F4312CA48E6DCA2,
        GROUP_NAME,
        "count_rust_a_ctiveonlinekeylogger_7f4312ca48e6dca2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f4312ca48e6dca2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f4312ca48e6dca2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f4312ca48e6dca2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f4312ca48e6dca2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f4312ca48e6dca2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f4312ca48e6dca2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f4312ca48e6dca2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f4312ca48e6dca2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f4312ca48e6dca2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f4312ca48e6dca2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f4312ca48e6dca2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f4312ca48e6dca2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f4312ca48e6dca2)]
    fn rust_7f4312ca48e6dca2(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f4312ca48e6dca2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f4312ca48e6dca2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F4312CA48E6DCA2,
        GROUP_NAME,
        "count_rust_a_ctiveonlinekeylogger_7f4312ca48e6dca2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f4312ca48e6dca2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f4312ca48e6dca2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f4312ca48e6dca2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f4312ca48e6dca2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f4312ca48e6dca2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f4312ca48e6dca2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f4312ca48e6dca2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f4312ca48e6dca2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f4312ca48e6dca2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f4312ca48e6dca2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f4312ca48e6dca2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f4312ca48e6dca2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f4312ca48e6dca2)]
    fn reference_7f4312ca48e6dca2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f4312ca48e6dca2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8169debd2189c093(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8169DEBD2189C093,
        GROUP_NAME,
        "count_rust_android_eclair_8169debd2189c093"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8169debd2189c093)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8169debd2189c093)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8169debd2189c093)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8169debd2189c093)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8169debd2189c093)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8169debd2189c093)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8169debd2189c093)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8169debd2189c093)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8169debd2189c093)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8169debd2189c093)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8169debd2189c093)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8169debd2189c093)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8169debd2189c093)]
    fn rust_8169debd2189c093(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8169debd2189c093"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8169debd2189c093(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8169DEBD2189C093,
        GROUP_NAME,
        "count_rust_android_eclair_8169debd2189c093"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8169debd2189c093)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8169debd2189c093)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8169debd2189c093)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8169debd2189c093)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8169debd2189c093)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8169debd2189c093)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8169debd2189c093)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8169debd2189c093)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8169debd2189c093)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8169debd2189c093)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8169debd2189c093)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8169debd2189c093)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8169debd2189c093)]
    fn reference_8169debd2189c093(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8169debd2189c093"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8214a91e32533ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8214A91E32533ACE,
        GROUP_NAME,
        "count_rust_n_ot_sure_what_8214a91e32533ace"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8214a91e32533ace)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8214a91e32533ace)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8214a91e32533ace)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8214a91e32533ace)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8214a91e32533ace)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8214a91e32533ace)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8214a91e32533ace)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8214a91e32533ace)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8214a91e32533ace)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8214a91e32533ace)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8214a91e32533ace)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8214a91e32533ace)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8214a91e32533ace)]
    fn rust_8214a91e32533ace(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8214a91e32533ace"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8214a91e32533ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8214A91E32533ACE,
        GROUP_NAME,
        "count_rust_n_ot_sure_what_8214a91e32533ace"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8214a91e32533ace)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8214a91e32533ace)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8214a91e32533ace)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8214a91e32533ace)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8214a91e32533ace)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8214a91e32533ace)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8214a91e32533ace)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8214a91e32533ace)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8214a91e32533ace)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8214a91e32533ace)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8214a91e32533ace)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8214a91e32533ace)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8214a91e32533ace)]
    fn reference_8214a91e32533ace(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8214a91e32533ace"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_836dea25250669ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_836DEA25250669EA,
        GROUP_NAME,
        "count_rust_bot_openurl_836dea25250669ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_836dea25250669ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_836dea25250669ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_836dea25250669ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_836dea25250669ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_836dea25250669ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_836dea25250669ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_836dea25250669ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_836dea25250669ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_836dea25250669ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_836dea25250669ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_836dea25250669ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_836dea25250669ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_836dea25250669ea)]
    fn rust_836dea25250669ea(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_836dea25250669ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_836dea25250669ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_836DEA25250669EA,
        GROUP_NAME,
        "count_rust_bot_openurl_836dea25250669ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_836dea25250669ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_836dea25250669ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_836dea25250669ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_836dea25250669ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_836dea25250669ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_836dea25250669ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_836dea25250669ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_836dea25250669ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_836dea25250669ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_836dea25250669ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_836dea25250669ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_836dea25250669ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_836dea25250669ea)]
    fn reference_836dea25250669ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_836dea25250669ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_891c81c5cda93c1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_891C81C5CDA93C1C,
        GROUP_NAME,
        "count_rust_u_nitinstallserver_891c81c5cda93c1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_891c81c5cda93c1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_891c81c5cda93c1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_891c81c5cda93c1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_891c81c5cda93c1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_891c81c5cda93c1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_891c81c5cda93c1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_891c81c5cda93c1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_891c81c5cda93c1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_891c81c5cda93c1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_891c81c5cda93c1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_891c81c5cda93c1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_891c81c5cda93c1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_891c81c5cda93c1c)]
    fn rust_891c81c5cda93c1c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_891c81c5cda93c1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_891c81c5cda93c1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_891C81C5CDA93C1C,
        GROUP_NAME,
        "count_rust_u_nitinstallserver_891c81c5cda93c1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_891c81c5cda93c1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_891c81c5cda93c1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_891c81c5cda93c1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_891c81c5cda93c1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_891c81c5cda93c1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_891c81c5cda93c1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_891c81c5cda93c1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_891c81c5cda93c1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_891c81c5cda93c1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_891c81c5cda93c1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_891c81c5cda93c1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_891c81c5cda93c1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_891c81c5cda93c1c)]
    fn reference_891c81c5cda93c1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_891c81c5cda93c1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8962527d24551984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8962527D24551984,
        GROUP_NAME,
        "count_rust_o_wning_pci_bus_8962527d24551984"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8962527d24551984)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8962527d24551984)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8962527d24551984)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8962527d24551984)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8962527d24551984)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8962527d24551984)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8962527d24551984)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8962527d24551984)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8962527d24551984)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8962527d24551984)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8962527d24551984)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8962527d24551984)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8962527d24551984)]
    fn rust_8962527d24551984(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8962527d24551984"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8962527d24551984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8962527D24551984,
        GROUP_NAME,
        "count_rust_o_wning_pci_bus_8962527d24551984"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8962527d24551984)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8962527d24551984)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8962527d24551984)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8962527d24551984)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8962527d24551984)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8962527d24551984)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8962527d24551984)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8962527d24551984)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8962527d24551984)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8962527d24551984)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8962527d24551984)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8962527d24551984)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8962527d24551984)]
    fn reference_8962527d24551984(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8962527d24551984"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8de329c926fe39a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DE329C926FE39A8,
        GROUP_NAME,
        "count_rust_d_dossynflood_8de329c926fe39a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8de329c926fe39a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8de329c926fe39a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8de329c926fe39a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8de329c926fe39a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8de329c926fe39a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8de329c926fe39a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8de329c926fe39a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8de329c926fe39a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8de329c926fe39a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8de329c926fe39a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8de329c926fe39a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8de329c926fe39a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8de329c926fe39a8)]
    fn rust_8de329c926fe39a8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8de329c926fe39a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8de329c926fe39a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DE329C926FE39A8,
        GROUP_NAME,
        "count_rust_d_dossynflood_8de329c926fe39a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8de329c926fe39a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8de329c926fe39a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8de329c926fe39a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8de329c926fe39a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8de329c926fe39a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8de329c926fe39a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8de329c926fe39a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8de329c926fe39a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8de329c926fe39a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8de329c926fe39a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8de329c926fe39a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8de329c926fe39a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8de329c926fe39a8)]
    fn reference_8de329c926fe39a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8de329c926fe39a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fdacec41f203538(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FDACEC41F203538,
        GROUP_NAME,
        "count_rust_android_froyo_8fdacec41f203538"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fdacec41f203538)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fdacec41f203538)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fdacec41f203538)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fdacec41f203538)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fdacec41f203538)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fdacec41f203538)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fdacec41f203538)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fdacec41f203538)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fdacec41f203538)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fdacec41f203538)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fdacec41f203538)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fdacec41f203538)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fdacec41f203538)]
    fn rust_8fdacec41f203538(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fdacec41f203538"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fdacec41f203538(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FDACEC41F203538,
        GROUP_NAME,
        "count_rust_android_froyo_8fdacec41f203538"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fdacec41f203538)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fdacec41f203538)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fdacec41f203538)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fdacec41f203538)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fdacec41f203538)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fdacec41f203538)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fdacec41f203538)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fdacec41f203538)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fdacec41f203538)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fdacec41f203538)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fdacec41f203538)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fdacec41f203538)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fdacec41f203538)]
    fn reference_8fdacec41f203538(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fdacec41f203538"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9099e1404970f9ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9099E1404970F9EE,
        GROUP_NAME,
        "count_rust_a_ctiveofflinekeylogger_9099e1404970f9ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9099e1404970f9ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9099e1404970f9ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9099e1404970f9ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9099e1404970f9ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9099e1404970f9ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9099e1404970f9ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9099e1404970f9ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9099e1404970f9ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9099e1404970f9ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9099e1404970f9ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9099e1404970f9ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9099e1404970f9ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9099e1404970f9ee)]
    fn rust_9099e1404970f9ee(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9099e1404970f9ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9099e1404970f9ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9099E1404970F9EE,
        GROUP_NAME,
        "count_rust_a_ctiveofflinekeylogger_9099e1404970f9ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9099e1404970f9ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9099e1404970f9ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9099e1404970f9ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9099e1404970f9ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9099e1404970f9ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9099e1404970f9ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9099e1404970f9ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9099e1404970f9ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9099e1404970f9ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9099e1404970f9ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9099e1404970f9ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9099e1404970f9ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9099e1404970f9ee)]
    fn reference_9099e1404970f9ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9099e1404970f9ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93c958034b3e60b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93C958034B3E60B9,
        GROUP_NAME,
        "count_rust_bot_ping_93c958034b3e60b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93c958034b3e60b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93c958034b3e60b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93c958034b3e60b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93c958034b3e60b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93c958034b3e60b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93c958034b3e60b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93c958034b3e60b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93c958034b3e60b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93c958034b3e60b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93c958034b3e60b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93c958034b3e60b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93c958034b3e60b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93c958034b3e60b9)]
    fn rust_93c958034b3e60b9(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93c958034b3e60b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93c958034b3e60b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93C958034B3E60B9,
        GROUP_NAME,
        "count_rust_bot_ping_93c958034b3e60b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93c958034b3e60b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93c958034b3e60b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93c958034b3e60b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93c958034b3e60b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93c958034b3e60b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93c958034b3e60b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93c958034b3e60b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93c958034b3e60b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93c958034b3e60b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93c958034b3e60b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93c958034b3e60b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93c958034b3e60b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93c958034b3e60b9)]
    fn reference_93c958034b3e60b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93c958034b3e60b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94caaea40a2309c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94CAAEA40A2309C7,
        GROUP_NAME,
        "count_rust_i_m_going_to_94caaea40a2309c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94caaea40a2309c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94caaea40a2309c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94caaea40a2309c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94caaea40a2309c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94caaea40a2309c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94caaea40a2309c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94caaea40a2309c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94caaea40a2309c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94caaea40a2309c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94caaea40a2309c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94caaea40a2309c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94caaea40a2309c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94caaea40a2309c7)]
    fn rust_94caaea40a2309c7(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94caaea40a2309c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94caaea40a2309c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94CAAEA40A2309C7,
        GROUP_NAME,
        "count_rust_i_m_going_to_94caaea40a2309c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94caaea40a2309c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94caaea40a2309c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94caaea40a2309c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94caaea40a2309c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94caaea40a2309c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94caaea40a2309c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94caaea40a2309c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94caaea40a2309c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94caaea40a2309c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94caaea40a2309c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94caaea40a2309c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94caaea40a2309c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94caaea40a2309c7)]
    fn reference_94caaea40a2309c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94caaea40a2309c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cfe70ad47a6eae3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9CFE70AD47A6EAE3,
        GROUP_NAME,
        "count_rust_t_mrscreenshot_9cfe70ad47a6eae3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9cfe70ad47a6eae3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cfe70ad47a6eae3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cfe70ad47a6eae3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cfe70ad47a6eae3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cfe70ad47a6eae3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cfe70ad47a6eae3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cfe70ad47a6eae3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cfe70ad47a6eae3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cfe70ad47a6eae3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cfe70ad47a6eae3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cfe70ad47a6eae3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cfe70ad47a6eae3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cfe70ad47a6eae3)]
    fn rust_9cfe70ad47a6eae3(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cfe70ad47a6eae3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cfe70ad47a6eae3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CFE70AD47A6EAE3,
        GROUP_NAME,
        "count_rust_t_mrscreenshot_9cfe70ad47a6eae3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cfe70ad47a6eae3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cfe70ad47a6eae3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cfe70ad47a6eae3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cfe70ad47a6eae3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cfe70ad47a6eae3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cfe70ad47a6eae3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cfe70ad47a6eae3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cfe70ad47a6eae3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cfe70ad47a6eae3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cfe70ad47a6eae3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cfe70ad47a6eae3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cfe70ad47a6eae3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cfe70ad47a6eae3)]
    fn reference_9cfe70ad47a6eae3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cfe70ad47a6eae3"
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
                criterion::BenchmarkId::new(RUST_5BAC0DD841CD6A2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bac0dd841cd6a2b(regime);
                    bencher.iter(|| rust_5bac0dd841cd6a2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BAC0DD841CD6A2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bac0dd841cd6a2b(regime);
                    bencher.iter(|| reference_5bac0dd841cd6a2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CE53881C16DF04C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ce53881c16df04c(regime);
                    bencher.iter(|| rust_5ce53881c16df04c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CE53881C16DF04C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ce53881c16df04c(regime);
                    bencher.iter(|| reference_5ce53881c16df04c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D6A49C09F83AFAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d6a49c09f83afaf(regime);
                    bencher.iter(|| rust_5d6a49c09f83afaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D6A49C09F83AFAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d6a49c09f83afaf(regime);
                    bencher.iter(|| reference_5d6a49c09f83afaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E8AA722E40A6B56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e8aa722e40a6b56(regime);
                    bencher.iter(|| rust_5e8aa722e40a6b56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E8AA722E40A6B56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e8aa722e40a6b56(regime);
                    bencher.iter(|| reference_5e8aa722e40a6b56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_621F542801E28EA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_621f542801e28ea3(regime);
                    bencher.iter(|| rust_621f542801e28ea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_621F542801E28EA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_621f542801e28ea3(regime);
                    bencher.iter(|| reference_621f542801e28ea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6250B8ECB20FE799.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6250b8ecb20fe799(regime);
                    bencher.iter(|| rust_6250b8ecb20fe799(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6250B8ECB20FE799.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6250b8ecb20fe799(regime);
                    bencher.iter(|| reference_6250b8ecb20fe799(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_632B3D7AA7CC9AFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_632b3d7aa7cc9afd(regime);
                    bencher.iter(|| rust_632b3d7aa7cc9afd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_632B3D7AA7CC9AFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_632b3d7aa7cc9afd(regime);
                    bencher.iter(|| reference_632b3d7aa7cc9afd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63341ADC0BF7C24B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63341adc0bf7c24b(regime);
                    bencher.iter(|| rust_63341adc0bf7c24b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63341ADC0BF7C24B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63341adc0bf7c24b(regime);
                    bencher.iter(|| reference_63341adc0bf7c24b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_644188A97AE356C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_644188a97ae356c5(regime);
                    bencher.iter(|| rust_644188a97ae356c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_644188A97AE356C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_644188a97ae356c5(regime);
                    bencher.iter(|| reference_644188a97ae356c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66CF8C21F7B949E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66cf8c21f7b949e5(regime);
                    bencher.iter(|| rust_66cf8c21f7b949e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66CF8C21F7B949E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66cf8c21f7b949e5(regime);
                    bencher.iter(|| reference_66cf8c21f7b949e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68B05E27D430B0B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68b05e27d430b0b8(regime);
                    bencher.iter(|| rust_68b05e27d430b0b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68B05E27D430B0B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68b05e27d430b0b8(regime);
                    bencher.iter(|| reference_68b05e27d430b0b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C611029523AB7D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c611029523ab7d1(regime);
                    bencher.iter(|| rust_6c611029523ab7d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C611029523AB7D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c611029523ab7d1(regime);
                    bencher.iter(|| reference_6c611029523ab7d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CAA2EE785CD38F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6caa2ee785cd38f4(regime);
                    bencher.iter(|| rust_6caa2ee785cd38f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CAA2EE785CD38F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6caa2ee785cd38f4(regime);
                    bencher.iter(|| reference_6caa2ee785cd38f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CB6221906105030.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6cb6221906105030(regime);
                    bencher.iter(|| rust_6cb6221906105030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CB6221906105030.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6cb6221906105030(regime);
                    bencher.iter(|| reference_6cb6221906105030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FD019A1C95522C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fd019a1c95522c6(regime);
                    bencher.iter(|| rust_6fd019a1c95522c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FD019A1C95522C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fd019a1c95522c6(regime);
                    bencher.iter(|| reference_6fd019a1c95522c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_742FF4D8C485FA1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_742ff4d8c485fa1e(regime);
                    bencher.iter(|| rust_742ff4d8c485fa1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_742FF4D8C485FA1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_742ff4d8c485fa1e(regime);
                    bencher.iter(|| reference_742ff4d8c485fa1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76B108A10EA1F407.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76b108a10ea1f407(regime);
                    bencher.iter(|| rust_76b108a10ea1f407(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76B108A10EA1F407.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76b108a10ea1f407(regime);
                    bencher.iter(|| reference_76b108a10ea1f407(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_792320918278134C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_792320918278134c(regime);
                    bencher.iter(|| rust_792320918278134c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_792320918278134C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_792320918278134c(regime);
                    bencher.iter(|| reference_792320918278134c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A1EC120D5AA2EFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a1ec120d5aa2efb(regime);
                    bencher.iter(|| rust_7a1ec120d5aa2efb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A1EC120D5AA2EFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a1ec120d5aa2efb(regime);
                    bencher.iter(|| reference_7a1ec120d5aa2efb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B342F17428E6832.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b342f17428e6832(regime);
                    bencher.iter(|| rust_7b342f17428e6832(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B342F17428E6832.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b342f17428e6832(regime);
                    bencher.iter(|| reference_7b342f17428e6832(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F4312CA48E6DCA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f4312ca48e6dca2(regime);
                    bencher.iter(|| rust_7f4312ca48e6dca2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F4312CA48E6DCA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f4312ca48e6dca2(regime);
                    bencher.iter(|| reference_7f4312ca48e6dca2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8169DEBD2189C093.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8169debd2189c093(regime);
                    bencher.iter(|| rust_8169debd2189c093(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8169DEBD2189C093.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8169debd2189c093(regime);
                    bencher.iter(|| reference_8169debd2189c093(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8214A91E32533ACE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8214a91e32533ace(regime);
                    bencher.iter(|| rust_8214a91e32533ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8214A91E32533ACE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8214a91e32533ace(regime);
                    bencher.iter(|| reference_8214a91e32533ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_836DEA25250669EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_836dea25250669ea(regime);
                    bencher.iter(|| rust_836dea25250669ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_836DEA25250669EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_836dea25250669ea(regime);
                    bencher.iter(|| reference_836dea25250669ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_891C81C5CDA93C1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_891c81c5cda93c1c(regime);
                    bencher.iter(|| rust_891c81c5cda93c1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_891C81C5CDA93C1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_891c81c5cda93c1c(regime);
                    bencher.iter(|| reference_891c81c5cda93c1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8962527D24551984.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8962527d24551984(regime);
                    bencher.iter(|| rust_8962527d24551984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8962527D24551984.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8962527d24551984(regime);
                    bencher.iter(|| reference_8962527d24551984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DE329C926FE39A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8de329c926fe39a8(regime);
                    bencher.iter(|| rust_8de329c926fe39a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DE329C926FE39A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8de329c926fe39a8(regime);
                    bencher.iter(|| reference_8de329c926fe39a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FDACEC41F203538.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fdacec41f203538(regime);
                    bencher.iter(|| rust_8fdacec41f203538(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FDACEC41F203538.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fdacec41f203538(regime);
                    bencher.iter(|| reference_8fdacec41f203538(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9099E1404970F9EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9099e1404970f9ee(regime);
                    bencher.iter(|| rust_9099e1404970f9ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9099E1404970F9EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9099e1404970f9ee(regime);
                    bencher.iter(|| reference_9099e1404970f9ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93C958034B3E60B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93c958034b3e60b9(regime);
                    bencher.iter(|| rust_93c958034b3e60b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93C958034B3E60B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93c958034b3e60b9(regime);
                    bencher.iter(|| reference_93c958034b3e60b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94CAAEA40A2309C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94caaea40a2309c7(regime);
                    bencher.iter(|| rust_94caaea40a2309c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94CAAEA40A2309C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94caaea40a2309c7(regime);
                    bencher.iter(|| reference_94caaea40a2309c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CFE70AD47A6EAE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cfe70ad47a6eae3(regime);
                    bencher.iter(|| rust_9cfe70ad47a6eae3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CFE70AD47A6EAE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cfe70ad47a6eae3(regime);
                    bencher.iter(|| reference_9cfe70ad47a6eae3(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_5BAC0DD841CD6A2B , REFERENCE_5BAC0DD841CD6A2B , RUST_5CE53881C16DF04C , REFERENCE_5CE53881C16DF04C , RUST_5D6A49C09F83AFAF , REFERENCE_5D6A49C09F83AFAF , RUST_5E8AA722E40A6B56 , REFERENCE_5E8AA722E40A6B56 , RUST_621F542801E28EA3 , REFERENCE_621F542801E28EA3 , RUST_6250B8ECB20FE799 , REFERENCE_6250B8ECB20FE799 , RUST_632B3D7AA7CC9AFD , REFERENCE_632B3D7AA7CC9AFD , RUST_63341ADC0BF7C24B , REFERENCE_63341ADC0BF7C24B , RUST_644188A97AE356C5 , REFERENCE_644188A97AE356C5 , RUST_66CF8C21F7B949E5 , REFERENCE_66CF8C21F7B949E5 , RUST_68B05E27D430B0B8 , REFERENCE_68B05E27D430B0B8 , RUST_6C611029523AB7D1 , REFERENCE_6C611029523AB7D1 , RUST_6CAA2EE785CD38F4 , REFERENCE_6CAA2EE785CD38F4 , RUST_6CB6221906105030 , REFERENCE_6CB6221906105030 , RUST_6FD019A1C95522C6 , REFERENCE_6FD019A1C95522C6 , RUST_742FF4D8C485FA1E , REFERENCE_742FF4D8C485FA1E , RUST_76B108A10EA1F407 , REFERENCE_76B108A10EA1F407 , RUST_792320918278134C , REFERENCE_792320918278134C , RUST_7A1EC120D5AA2EFB , REFERENCE_7A1EC120D5AA2EFB , RUST_7B342F17428E6832 , REFERENCE_7B342F17428E6832 , RUST_7F4312CA48E6DCA2 , REFERENCE_7F4312CA48E6DCA2 , RUST_8169DEBD2189C093 , REFERENCE_8169DEBD2189C093 , RUST_8214A91E32533ACE , REFERENCE_8214A91E32533ACE , RUST_836DEA25250669EA , REFERENCE_836DEA25250669EA , RUST_891C81C5CDA93C1C , REFERENCE_891C81C5CDA93C1C , RUST_8962527D24551984 , REFERENCE_8962527D24551984 , RUST_8DE329C926FE39A8 , REFERENCE_8DE329C926FE39A8 , RUST_8FDACEC41F203538 , REFERENCE_8FDACEC41F203538 , RUST_9099E1404970F9EE , REFERENCE_9099E1404970F9EE , RUST_93C958034B3E60B9 , REFERENCE_93C958034B3E60B9 , RUST_94CAAEA40A2309C7 , REFERENCE_94CAAEA40A2309C7 , RUST_9CFE70AD47A6EAE3 , REFERENCE_9CFE70AD47A6EAE3] , } , } ,);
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
