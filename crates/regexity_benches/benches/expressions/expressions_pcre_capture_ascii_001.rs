//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_capture_ascii_001";
regexity::regex!(Native0, "(luakit)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(luakit)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(</)(template)(>)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(</)(template)(>)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(CF)(Network)/6(7)(2)\\.1\\.15", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(CF)(Network)/6(7)(2)\\.1\\.15", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(CFNetwork)/(6)(0)9", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(CFNetwork)/(6)(0)9", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(Web0S); Linux/(SmartTV)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(Web0S); Linux/(SmartTV)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(Trident)/(4)\\.(0)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(Trident)/(4)\\.(0)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(Trident)/(6)\\.(0)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(Trident)/(6)\\.(0)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(Trident)/(5)\\.(0)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(Trident)/(5)\\.(0)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(CFNetwork)/6(7)2\\.(1)\\.(1)4", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(CFNetwork)/6(7)2\\.(1)\\.(1)4", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(CFNetwork)/6(7)2\\.(1)\\.13", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(CFNetwork)/6(7)2\\.(1)\\.13", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(CFNetwork)/(4)85\\.1(3)\\.9", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(CFNetwork)/(4)85\\.1(3)\\.9", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(CFNetwork)/(5)48\\.(1)\\.4", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(CFNetwork)/(5)48\\.(1)\\.4", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(CFNetwork)/(6)09\\.(1)\\.4", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(CFNetwork)/(6)09\\.(1)\\.4", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(v)112O00000000\\.dat", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(v)112O00000000\\.dat", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(g)et_MachineName", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(g)et_MachineName", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(VOX) Music Player", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(VOX) Music Player", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(G)etVolumeInformation", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(G)etVolumeInformation", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(Obigo)\\-Browser", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(Obigo)\\-Browser", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(m)odScreencap", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(m)odScreencap", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(F)ILENAME,ENCRYPTION,VERSION,CRC,PASSWORD 1,PASSWORD 2,PASSWORD 3,PATH,SIZE,LAST MODIFICATION DATE,ERROR",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(F)ILENAME,ENCRYPTION,VERSION,CRC,PASSWORD 1,PASSWORD 2,PASSWORD 3,PATH,SIZE,LAST MODIFICATION DATE,ERROR",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(#)BOT#URLUpdate", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(#)BOT#URLUpdate", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(t)mrWebHide", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(t)mrWebHide", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(t)mrGrabber", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(t)mrGrabber", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(U)nitBinder", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(U)nitBinder", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(s)111o00000000\\.dat", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(s)111o00000000\\.dat", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(g)et_UserName", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(g)et_UserName", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(g)et_LastWriteTime", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(g)et_LastWriteTime", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(t)mrBlink", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(t)mrBlink", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(U)pdating CPU microcode", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(U)pdating CPU microcode", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(Android) Honeycomb", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(Android) Honeycomb", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(t)mrCrazy", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(t)mrCrazy", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(U)RL,PASSWORD TYPE,USERNAME,PASSWORD,USERNAME FIELD,PASSWORD FIELD",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(U)RL,PASSWORD TYPE,USERNAME,PASSWORD,USERNAME FIELD,PASSWORD FIELD",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3121usize,
        id: "ec9ed26328069630",
        pattern: "(luakit)",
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
        index: 782usize,
        id: "65f527b1f35fcbf9",
        pattern: "(</)(template)(>)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vuejs/vetur/blob/96aaa707f8ca629f0883c57a47adb0e58995936d/syntaxes/vue.tmLanguage.json",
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
        index: 1864usize,
        id: "1a099485d25eba27",
        pattern: "(CF)(Network)/6(7)(2)\\.1\\.15",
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
        index: 1873usize,
        id: "1e8587dd7c89704b",
        pattern: "(CFNetwork)/(6)(0)9",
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
        index: 2239usize,
        id: "fa2d109ef14e3015",
        pattern: "(Web0S); Linux/(SmartTV)",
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
        index: 2198usize,
        id: "3d17a2766eff2a05",
        pattern: "(Trident)/(4)\\.(0)",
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
        index: 2200usize,
        id: "f6c9137c44958653",
        pattern: "(Trident)/(6)\\.(0)",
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
        index: 2199usize,
        id: "ffe6d3a91043bb32",
        pattern: "(Trident)/(5)\\.(0)",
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
        index: 1876usize,
        id: "e7b8eb73eec1e448",
        pattern: "(CFNetwork)/6(7)2\\.(1)\\.(1)4",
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
        index: 1877usize,
        id: "281e95337ef174be",
        pattern: "(CFNetwork)/6(7)2\\.(1)\\.13",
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
        index: 1869usize,
        id: "536233a9c4816164",
        pattern: "(CFNetwork)/(4)85\\.1(3)\\.9",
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
        index: 1871usize,
        id: "5ca7c3b6969c6dbc",
        pattern: "(CFNetwork)/(5)48\\.(1)\\.4",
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
        index: 1874usize,
        id: "acfdc9aef82913dc",
        pattern: "(CFNetwork)/(6)09\\.(1)\\.4",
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
        index: 3230usize,
        id: "003cf0ad44b396ee",
        pattern: "(v)112O00000000\\.dat",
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
        index: 3061usize,
        id: "017a8eddf16f2517",
        pattern: "(g)et_MachineName",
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
        index: 2225usize,
        id: "03ad10efe10c09c1",
        pattern: "(VOX) Music Player",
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
        index: 1959usize,
        id: "05ae0078ceca776a",
        pattern: "(G)etVolumeInformation",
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
        index: 2065usize,
        id: "060eec38707f8043",
        pattern: "(Obigo)\\-Browser",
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
        index: 3137usize,
        id: "096d44fdd37293b2",
        pattern: "(m)odScreencap",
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
        index: 1936usize,
        id: "09cc6907c5285693",
        pattern: "(F)ILENAME,ENCRYPTION,VERSION,CRC,PASSWORD 1,PASSWORD 2,PASSWORD 3,PATH,SIZE,LAST MODIFICATION DATE,ERROR",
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
        index: 513usize,
        id: "0a98b56523f96557",
        pattern: "(#)BOT#URLUpdate",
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
        index: 3217usize,
        id: "0cd386bb6d39f63f",
        pattern: "(t)mrWebHide",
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
        index: 3206usize,
        id: "0ea5565390d48d3e",
        pattern: "(t)mrGrabber",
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
        index: 2208usize,
        id: "0f4f4e17b73966b0",
        pattern: "(U)nitBinder",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Xtreme.yar",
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
        index: 3182usize,
        id: "0f5d2892d860c8a4",
        pattern: "(s)111o00000000\\.dat",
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
        index: 3062usize,
        id: "0f73d069f8888537",
        pattern: "(g)et_UserName",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_Njrat.yar",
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
        index: 3060usize,
        id: "117b5d9894200813",
        pattern: "(g)et_LastWriteTime",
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
        index: 3199usize,
        id: "1549664f2773b70b",
        pattern: "(t)mrBlink",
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
        index: 2218usize,
        id: "17bc35d739a18dbb",
        pattern: "(U)pdating CPU microcode",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 1825usize,
        id: "18d8f06197952433",
        pattern: "(Android) Honeycomb",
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
        index: 3202usize,
        id: "19cf2b54edd70c40",
        pattern: "(t)mrCrazy",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_BlackShades.yar",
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
        index: 2205usize,
        id: "1a3ac726a6f9b318",
        pattern: "(U)RL,PASSWORD TYPE,USERNAME,PASSWORD,USERNAME FIELD,PASSWORD FIELD",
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
    fn setup_rust_ec9ed26328069630(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC9ED26328069630,
        GROUP_NAME,
        "count_rust_luakit_ec9ed26328069630"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec9ed26328069630)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec9ed26328069630)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec9ed26328069630)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec9ed26328069630)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec9ed26328069630)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec9ed26328069630)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec9ed26328069630)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec9ed26328069630)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec9ed26328069630)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec9ed26328069630)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec9ed26328069630)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec9ed26328069630)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec9ed26328069630)]
    fn rust_ec9ed26328069630(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec9ed26328069630"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec9ed26328069630(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC9ED26328069630,
        GROUP_NAME,
        "count_rust_luakit_ec9ed26328069630"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec9ed26328069630)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec9ed26328069630)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec9ed26328069630)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec9ed26328069630)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec9ed26328069630)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec9ed26328069630)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec9ed26328069630)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec9ed26328069630)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec9ed26328069630)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec9ed26328069630)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec9ed26328069630)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec9ed26328069630)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec9ed26328069630)]
    fn reference_ec9ed26328069630(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec9ed26328069630"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65f527b1f35fcbf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65F527B1F35FCBF9,
        GROUP_NAME,
        "count_rust_template_65f527b1f35fcbf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65f527b1f35fcbf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65f527b1f35fcbf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65f527b1f35fcbf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65f527b1f35fcbf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65f527b1f35fcbf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65f527b1f35fcbf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65f527b1f35fcbf9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65f527b1f35fcbf9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65f527b1f35fcbf9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65f527b1f35fcbf9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65f527b1f35fcbf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65f527b1f35fcbf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65f527b1f35fcbf9)]
    fn rust_65f527b1f35fcbf9(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65f527b1f35fcbf9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65f527b1f35fcbf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65F527B1F35FCBF9,
        GROUP_NAME,
        "count_rust_template_65f527b1f35fcbf9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65f527b1f35fcbf9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65f527b1f35fcbf9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65f527b1f35fcbf9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65f527b1f35fcbf9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65f527b1f35fcbf9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65f527b1f35fcbf9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65f527b1f35fcbf9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65f527b1f35fcbf9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65f527b1f35fcbf9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65f527b1f35fcbf9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65f527b1f35fcbf9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65f527b1f35fcbf9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65f527b1f35fcbf9)]
    fn reference_65f527b1f35fcbf9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65f527b1f35fcbf9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a099485d25eba27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A099485D25EBA27,
        GROUP_NAME,
        "count_rust_cf_network_6_7_1a099485d25eba27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a099485d25eba27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a099485d25eba27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a099485d25eba27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a099485d25eba27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a099485d25eba27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a099485d25eba27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a099485d25eba27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a099485d25eba27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a099485d25eba27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a099485d25eba27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a099485d25eba27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a099485d25eba27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a099485d25eba27)]
    fn rust_1a099485d25eba27(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a099485d25eba27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a099485d25eba27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A099485D25EBA27,
        GROUP_NAME,
        "count_rust_cf_network_6_7_1a099485d25eba27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a099485d25eba27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a099485d25eba27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a099485d25eba27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a099485d25eba27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a099485d25eba27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a099485d25eba27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a099485d25eba27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a099485d25eba27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a099485d25eba27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a099485d25eba27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a099485d25eba27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a099485d25eba27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a099485d25eba27)]
    fn reference_1a099485d25eba27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a099485d25eba27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e8587dd7c89704b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E8587DD7C89704B,
        GROUP_NAME,
        "count_rust_cfnetwork_6_0_9_1e8587dd7c89704b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e8587dd7c89704b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e8587dd7c89704b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e8587dd7c89704b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e8587dd7c89704b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e8587dd7c89704b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e8587dd7c89704b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e8587dd7c89704b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e8587dd7c89704b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e8587dd7c89704b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e8587dd7c89704b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e8587dd7c89704b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e8587dd7c89704b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e8587dd7c89704b)]
    fn rust_1e8587dd7c89704b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e8587dd7c89704b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e8587dd7c89704b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E8587DD7C89704B,
        GROUP_NAME,
        "count_rust_cfnetwork_6_0_9_1e8587dd7c89704b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e8587dd7c89704b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e8587dd7c89704b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e8587dd7c89704b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e8587dd7c89704b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e8587dd7c89704b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e8587dd7c89704b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e8587dd7c89704b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e8587dd7c89704b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e8587dd7c89704b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e8587dd7c89704b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e8587dd7c89704b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e8587dd7c89704b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e8587dd7c89704b)]
    fn reference_1e8587dd7c89704b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e8587dd7c89704b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa2d109ef14e3015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA2D109EF14E3015,
        GROUP_NAME,
        "count_rust_web0s_linux_smarttv_fa2d109ef14e3015"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa2d109ef14e3015)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa2d109ef14e3015)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa2d109ef14e3015)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa2d109ef14e3015)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa2d109ef14e3015)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa2d109ef14e3015)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa2d109ef14e3015)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa2d109ef14e3015)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa2d109ef14e3015)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa2d109ef14e3015)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa2d109ef14e3015)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa2d109ef14e3015)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa2d109ef14e3015)]
    fn rust_fa2d109ef14e3015(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa2d109ef14e3015"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa2d109ef14e3015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA2D109EF14E3015,
        GROUP_NAME,
        "count_rust_web0s_linux_smarttv_fa2d109ef14e3015"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa2d109ef14e3015)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa2d109ef14e3015)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa2d109ef14e3015)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa2d109ef14e3015)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa2d109ef14e3015)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa2d109ef14e3015)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa2d109ef14e3015)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa2d109ef14e3015)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa2d109ef14e3015)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa2d109ef14e3015)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa2d109ef14e3015)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa2d109ef14e3015)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa2d109ef14e3015)]
    fn reference_fa2d109ef14e3015(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa2d109ef14e3015"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d17a2766eff2a05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D17A2766EFF2A05,
        GROUP_NAME,
        "count_rust_trident_4_0_3d17a2766eff2a05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d17a2766eff2a05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d17a2766eff2a05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d17a2766eff2a05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d17a2766eff2a05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d17a2766eff2a05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d17a2766eff2a05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d17a2766eff2a05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d17a2766eff2a05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d17a2766eff2a05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d17a2766eff2a05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d17a2766eff2a05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d17a2766eff2a05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d17a2766eff2a05)]
    fn rust_3d17a2766eff2a05(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d17a2766eff2a05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d17a2766eff2a05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D17A2766EFF2A05,
        GROUP_NAME,
        "count_rust_trident_4_0_3d17a2766eff2a05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d17a2766eff2a05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d17a2766eff2a05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d17a2766eff2a05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d17a2766eff2a05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d17a2766eff2a05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d17a2766eff2a05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d17a2766eff2a05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d17a2766eff2a05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d17a2766eff2a05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d17a2766eff2a05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d17a2766eff2a05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d17a2766eff2a05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d17a2766eff2a05)]
    fn reference_3d17a2766eff2a05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d17a2766eff2a05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6c9137c44958653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6C9137C44958653,
        GROUP_NAME,
        "count_rust_trident_6_0_f6c9137c44958653"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6c9137c44958653)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6c9137c44958653)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6c9137c44958653)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6c9137c44958653)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6c9137c44958653)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6c9137c44958653)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6c9137c44958653)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6c9137c44958653)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6c9137c44958653)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6c9137c44958653)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6c9137c44958653)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6c9137c44958653)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6c9137c44958653)]
    fn rust_f6c9137c44958653(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6c9137c44958653"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6c9137c44958653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6C9137C44958653,
        GROUP_NAME,
        "count_rust_trident_6_0_f6c9137c44958653"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6c9137c44958653)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6c9137c44958653)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6c9137c44958653)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6c9137c44958653)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6c9137c44958653)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6c9137c44958653)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6c9137c44958653)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6c9137c44958653)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6c9137c44958653)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6c9137c44958653)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6c9137c44958653)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6c9137c44958653)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6c9137c44958653)]
    fn reference_f6c9137c44958653(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6c9137c44958653"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffe6d3a91043bb32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFE6D3A91043BB32,
        GROUP_NAME,
        "count_rust_trident_5_0_ffe6d3a91043bb32"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffe6d3a91043bb32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffe6d3a91043bb32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffe6d3a91043bb32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffe6d3a91043bb32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffe6d3a91043bb32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffe6d3a91043bb32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffe6d3a91043bb32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffe6d3a91043bb32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffe6d3a91043bb32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffe6d3a91043bb32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffe6d3a91043bb32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffe6d3a91043bb32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffe6d3a91043bb32)]
    fn rust_ffe6d3a91043bb32(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffe6d3a91043bb32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffe6d3a91043bb32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFE6D3A91043BB32,
        GROUP_NAME,
        "count_rust_trident_5_0_ffe6d3a91043bb32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffe6d3a91043bb32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffe6d3a91043bb32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffe6d3a91043bb32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffe6d3a91043bb32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffe6d3a91043bb32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffe6d3a91043bb32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffe6d3a91043bb32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffe6d3a91043bb32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffe6d3a91043bb32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffe6d3a91043bb32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffe6d3a91043bb32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffe6d3a91043bb32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffe6d3a91043bb32)]
    fn reference_ffe6d3a91043bb32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffe6d3a91043bb32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7b8eb73eec1e448(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7B8EB73EEC1E448,
        GROUP_NAME,
        "count_rust_cfnetwork_6_7_2_e7b8eb73eec1e448"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7b8eb73eec1e448)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7b8eb73eec1e448)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7b8eb73eec1e448)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7b8eb73eec1e448)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7b8eb73eec1e448)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7b8eb73eec1e448)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7b8eb73eec1e448)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7b8eb73eec1e448)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7b8eb73eec1e448)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7b8eb73eec1e448)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7b8eb73eec1e448)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7b8eb73eec1e448)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7b8eb73eec1e448)]
    fn rust_e7b8eb73eec1e448(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7b8eb73eec1e448"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7b8eb73eec1e448(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7B8EB73EEC1E448,
        GROUP_NAME,
        "count_rust_cfnetwork_6_7_2_e7b8eb73eec1e448"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7b8eb73eec1e448)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7b8eb73eec1e448)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7b8eb73eec1e448)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7b8eb73eec1e448)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7b8eb73eec1e448)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7b8eb73eec1e448)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7b8eb73eec1e448)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7b8eb73eec1e448)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7b8eb73eec1e448)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7b8eb73eec1e448)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7b8eb73eec1e448)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7b8eb73eec1e448)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7b8eb73eec1e448)]
    fn reference_e7b8eb73eec1e448(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7b8eb73eec1e448"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_281e95337ef174be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_281E95337EF174BE,
        GROUP_NAME,
        "count_rust_cfnetwork_6_7_2_281e95337ef174be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_281e95337ef174be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_281e95337ef174be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_281e95337ef174be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_281e95337ef174be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_281e95337ef174be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_281e95337ef174be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_281e95337ef174be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_281e95337ef174be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_281e95337ef174be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_281e95337ef174be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_281e95337ef174be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_281e95337ef174be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_281e95337ef174be)]
    fn rust_281e95337ef174be(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_281e95337ef174be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_281e95337ef174be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_281E95337EF174BE,
        GROUP_NAME,
        "count_rust_cfnetwork_6_7_2_281e95337ef174be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_281e95337ef174be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_281e95337ef174be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_281e95337ef174be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_281e95337ef174be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_281e95337ef174be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_281e95337ef174be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_281e95337ef174be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_281e95337ef174be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_281e95337ef174be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_281e95337ef174be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_281e95337ef174be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_281e95337ef174be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_281e95337ef174be)]
    fn reference_281e95337ef174be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_281e95337ef174be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_536233a9c4816164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_536233A9C4816164,
        GROUP_NAME,
        "count_rust_cfnetwork_4_85_1_536233a9c4816164"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_536233a9c4816164)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_536233a9c4816164)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_536233a9c4816164)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_536233a9c4816164)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_536233a9c4816164)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_536233a9c4816164)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_536233a9c4816164)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_536233a9c4816164)]
    #[bench::space_run(args = (8usize), setup = setup_rust_536233a9c4816164)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_536233a9c4816164)]
    #[bench::alternating(args = (10usize), setup = setup_rust_536233a9c4816164)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_536233a9c4816164)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_536233a9c4816164)]
    fn rust_536233a9c4816164(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_536233a9c4816164"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_536233a9c4816164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_536233A9C4816164,
        GROUP_NAME,
        "count_rust_cfnetwork_4_85_1_536233a9c4816164"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_536233a9c4816164)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_536233a9c4816164)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_536233a9c4816164)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_536233a9c4816164)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_536233a9c4816164)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_536233a9c4816164)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_536233a9c4816164)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_536233a9c4816164)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_536233a9c4816164)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_536233a9c4816164)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_536233a9c4816164)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_536233a9c4816164)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_536233a9c4816164)]
    fn reference_536233a9c4816164(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_536233a9c4816164"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ca7c3b6969c6dbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CA7C3B6969C6DBC,
        GROUP_NAME,
        "count_rust_cfnetwork_5_48_1_5ca7c3b6969c6dbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ca7c3b6969c6dbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ca7c3b6969c6dbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ca7c3b6969c6dbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ca7c3b6969c6dbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ca7c3b6969c6dbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ca7c3b6969c6dbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ca7c3b6969c6dbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ca7c3b6969c6dbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ca7c3b6969c6dbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ca7c3b6969c6dbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ca7c3b6969c6dbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ca7c3b6969c6dbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ca7c3b6969c6dbc)]
    fn rust_5ca7c3b6969c6dbc(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ca7c3b6969c6dbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ca7c3b6969c6dbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CA7C3B6969C6DBC,
        GROUP_NAME,
        "count_rust_cfnetwork_5_48_1_5ca7c3b6969c6dbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ca7c3b6969c6dbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ca7c3b6969c6dbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ca7c3b6969c6dbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ca7c3b6969c6dbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ca7c3b6969c6dbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ca7c3b6969c6dbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ca7c3b6969c6dbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ca7c3b6969c6dbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ca7c3b6969c6dbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ca7c3b6969c6dbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ca7c3b6969c6dbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ca7c3b6969c6dbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ca7c3b6969c6dbc)]
    fn reference_5ca7c3b6969c6dbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ca7c3b6969c6dbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acfdc9aef82913dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACFDC9AEF82913DC,
        GROUP_NAME,
        "count_rust_cfnetwork_6_09_1_acfdc9aef82913dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acfdc9aef82913dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acfdc9aef82913dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acfdc9aef82913dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acfdc9aef82913dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acfdc9aef82913dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acfdc9aef82913dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acfdc9aef82913dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acfdc9aef82913dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acfdc9aef82913dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acfdc9aef82913dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acfdc9aef82913dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acfdc9aef82913dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acfdc9aef82913dc)]
    fn rust_acfdc9aef82913dc(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acfdc9aef82913dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acfdc9aef82913dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACFDC9AEF82913DC,
        GROUP_NAME,
        "count_rust_cfnetwork_6_09_1_acfdc9aef82913dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acfdc9aef82913dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acfdc9aef82913dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acfdc9aef82913dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acfdc9aef82913dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acfdc9aef82913dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acfdc9aef82913dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acfdc9aef82913dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acfdc9aef82913dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acfdc9aef82913dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acfdc9aef82913dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acfdc9aef82913dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acfdc9aef82913dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acfdc9aef82913dc)]
    fn reference_acfdc9aef82913dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acfdc9aef82913dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_003cf0ad44b396ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_003CF0AD44B396EE,
        GROUP_NAME,
        "count_rust_v_112o00000000_dat_003cf0ad44b396ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_003cf0ad44b396ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_003cf0ad44b396ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_003cf0ad44b396ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_003cf0ad44b396ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_003cf0ad44b396ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_003cf0ad44b396ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_003cf0ad44b396ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_003cf0ad44b396ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_003cf0ad44b396ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_003cf0ad44b396ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_003cf0ad44b396ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_003cf0ad44b396ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_003cf0ad44b396ee)]
    fn rust_003cf0ad44b396ee(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_003cf0ad44b396ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_003cf0ad44b396ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_003CF0AD44B396EE,
        GROUP_NAME,
        "count_rust_v_112o00000000_dat_003cf0ad44b396ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_003cf0ad44b396ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_003cf0ad44b396ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_003cf0ad44b396ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_003cf0ad44b396ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_003cf0ad44b396ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_003cf0ad44b396ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_003cf0ad44b396ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_003cf0ad44b396ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_003cf0ad44b396ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_003cf0ad44b396ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_003cf0ad44b396ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_003cf0ad44b396ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_003cf0ad44b396ee)]
    fn reference_003cf0ad44b396ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_003cf0ad44b396ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_017a8eddf16f2517(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_017A8EDDF16F2517,
        GROUP_NAME,
        "count_rust_g_et_machinename_017a8eddf16f2517"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_017a8eddf16f2517)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_017a8eddf16f2517)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_017a8eddf16f2517)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_017a8eddf16f2517)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_017a8eddf16f2517)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_017a8eddf16f2517)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_017a8eddf16f2517)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_017a8eddf16f2517)]
    #[bench::space_run(args = (8usize), setup = setup_rust_017a8eddf16f2517)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_017a8eddf16f2517)]
    #[bench::alternating(args = (10usize), setup = setup_rust_017a8eddf16f2517)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_017a8eddf16f2517)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_017a8eddf16f2517)]
    fn rust_017a8eddf16f2517(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_017a8eddf16f2517"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_017a8eddf16f2517(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_017A8EDDF16F2517,
        GROUP_NAME,
        "count_rust_g_et_machinename_017a8eddf16f2517"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_017a8eddf16f2517)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_017a8eddf16f2517)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_017a8eddf16f2517)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_017a8eddf16f2517)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_017a8eddf16f2517)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_017a8eddf16f2517)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_017a8eddf16f2517)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_017a8eddf16f2517)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_017a8eddf16f2517)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_017a8eddf16f2517)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_017a8eddf16f2517)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_017a8eddf16f2517)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_017a8eddf16f2517)]
    fn reference_017a8eddf16f2517(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_017a8eddf16f2517"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03ad10efe10c09c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03AD10EFE10C09C1,
        GROUP_NAME,
        "count_rust_vox_music_player_03ad10efe10c09c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03ad10efe10c09c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03ad10efe10c09c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03ad10efe10c09c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03ad10efe10c09c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03ad10efe10c09c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03ad10efe10c09c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03ad10efe10c09c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03ad10efe10c09c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03ad10efe10c09c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03ad10efe10c09c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03ad10efe10c09c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03ad10efe10c09c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03ad10efe10c09c1)]
    fn rust_03ad10efe10c09c1(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03ad10efe10c09c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03ad10efe10c09c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03AD10EFE10C09C1,
        GROUP_NAME,
        "count_rust_vox_music_player_03ad10efe10c09c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03ad10efe10c09c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03ad10efe10c09c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03ad10efe10c09c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03ad10efe10c09c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03ad10efe10c09c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03ad10efe10c09c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03ad10efe10c09c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03ad10efe10c09c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03ad10efe10c09c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03ad10efe10c09c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03ad10efe10c09c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03ad10efe10c09c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03ad10efe10c09c1)]
    fn reference_03ad10efe10c09c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03ad10efe10c09c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05ae0078ceca776a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05AE0078CECA776A,
        GROUP_NAME,
        "count_rust_g_etvolumeinformation_05ae0078ceca776a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05ae0078ceca776a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05ae0078ceca776a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05ae0078ceca776a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05ae0078ceca776a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05ae0078ceca776a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05ae0078ceca776a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05ae0078ceca776a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05ae0078ceca776a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05ae0078ceca776a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05ae0078ceca776a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05ae0078ceca776a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05ae0078ceca776a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05ae0078ceca776a)]
    fn rust_05ae0078ceca776a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05ae0078ceca776a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05ae0078ceca776a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05AE0078CECA776A,
        GROUP_NAME,
        "count_rust_g_etvolumeinformation_05ae0078ceca776a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05ae0078ceca776a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05ae0078ceca776a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05ae0078ceca776a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05ae0078ceca776a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05ae0078ceca776a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05ae0078ceca776a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05ae0078ceca776a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05ae0078ceca776a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05ae0078ceca776a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05ae0078ceca776a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05ae0078ceca776a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05ae0078ceca776a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05ae0078ceca776a)]
    fn reference_05ae0078ceca776a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05ae0078ceca776a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_060eec38707f8043(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_060EEC38707F8043,
        GROUP_NAME,
        "count_rust_obigo_browser_060eec38707f8043"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_060eec38707f8043)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_060eec38707f8043)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_060eec38707f8043)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_060eec38707f8043)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_060eec38707f8043)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_060eec38707f8043)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_060eec38707f8043)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_060eec38707f8043)]
    #[bench::space_run(args = (8usize), setup = setup_rust_060eec38707f8043)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_060eec38707f8043)]
    #[bench::alternating(args = (10usize), setup = setup_rust_060eec38707f8043)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_060eec38707f8043)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_060eec38707f8043)]
    fn rust_060eec38707f8043(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_060eec38707f8043"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_060eec38707f8043(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_060EEC38707F8043,
        GROUP_NAME,
        "count_rust_obigo_browser_060eec38707f8043"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_060eec38707f8043)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_060eec38707f8043)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_060eec38707f8043)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_060eec38707f8043)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_060eec38707f8043)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_060eec38707f8043)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_060eec38707f8043)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_060eec38707f8043)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_060eec38707f8043)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_060eec38707f8043)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_060eec38707f8043)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_060eec38707f8043)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_060eec38707f8043)]
    fn reference_060eec38707f8043(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_060eec38707f8043"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_096d44fdd37293b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_096D44FDD37293B2,
        GROUP_NAME,
        "count_rust_m_odscreencap_096d44fdd37293b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_096d44fdd37293b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_096d44fdd37293b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_096d44fdd37293b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_096d44fdd37293b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_096d44fdd37293b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_096d44fdd37293b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_096d44fdd37293b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_096d44fdd37293b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_096d44fdd37293b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_096d44fdd37293b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_096d44fdd37293b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_096d44fdd37293b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_096d44fdd37293b2)]
    fn rust_096d44fdd37293b2(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_096d44fdd37293b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_096d44fdd37293b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_096D44FDD37293B2,
        GROUP_NAME,
        "count_rust_m_odscreencap_096d44fdd37293b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_096d44fdd37293b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_096d44fdd37293b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_096d44fdd37293b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_096d44fdd37293b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_096d44fdd37293b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_096d44fdd37293b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_096d44fdd37293b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_096d44fdd37293b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_096d44fdd37293b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_096d44fdd37293b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_096d44fdd37293b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_096d44fdd37293b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_096d44fdd37293b2)]
    fn reference_096d44fdd37293b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_096d44fdd37293b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09cc6907c5285693(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09CC6907C5285693,
        GROUP_NAME,
        "count_rust_f_ilename_encryption_version_09cc6907c5285693"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09cc6907c5285693)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09cc6907c5285693)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09cc6907c5285693)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09cc6907c5285693)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09cc6907c5285693)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09cc6907c5285693)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09cc6907c5285693)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09cc6907c5285693)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09cc6907c5285693)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09cc6907c5285693)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09cc6907c5285693)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09cc6907c5285693)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09cc6907c5285693)]
    fn rust_09cc6907c5285693(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09cc6907c5285693"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09cc6907c5285693(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09CC6907C5285693,
        GROUP_NAME,
        "count_rust_f_ilename_encryption_version_09cc6907c5285693"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09cc6907c5285693)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09cc6907c5285693)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09cc6907c5285693)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09cc6907c5285693)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09cc6907c5285693)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09cc6907c5285693)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09cc6907c5285693)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09cc6907c5285693)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09cc6907c5285693)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09cc6907c5285693)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09cc6907c5285693)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09cc6907c5285693)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09cc6907c5285693)]
    fn reference_09cc6907c5285693(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09cc6907c5285693"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a98b56523f96557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A98B56523F96557,
        GROUP_NAME,
        "count_rust_bot_urlupdate_0a98b56523f96557"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a98b56523f96557)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a98b56523f96557)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a98b56523f96557)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a98b56523f96557)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a98b56523f96557)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a98b56523f96557)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a98b56523f96557)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a98b56523f96557)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a98b56523f96557)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a98b56523f96557)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a98b56523f96557)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a98b56523f96557)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a98b56523f96557)]
    fn rust_0a98b56523f96557(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a98b56523f96557"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a98b56523f96557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A98B56523F96557,
        GROUP_NAME,
        "count_rust_bot_urlupdate_0a98b56523f96557"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a98b56523f96557)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a98b56523f96557)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a98b56523f96557)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a98b56523f96557)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a98b56523f96557)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a98b56523f96557)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a98b56523f96557)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a98b56523f96557)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a98b56523f96557)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a98b56523f96557)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a98b56523f96557)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a98b56523f96557)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a98b56523f96557)]
    fn reference_0a98b56523f96557(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a98b56523f96557"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cd386bb6d39f63f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CD386BB6D39F63F,
        GROUP_NAME,
        "count_rust_t_mrwebhide_0cd386bb6d39f63f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0cd386bb6d39f63f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cd386bb6d39f63f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cd386bb6d39f63f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cd386bb6d39f63f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cd386bb6d39f63f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cd386bb6d39f63f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cd386bb6d39f63f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cd386bb6d39f63f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cd386bb6d39f63f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cd386bb6d39f63f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cd386bb6d39f63f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cd386bb6d39f63f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cd386bb6d39f63f)]
    fn rust_0cd386bb6d39f63f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cd386bb6d39f63f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cd386bb6d39f63f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CD386BB6D39F63F,
        GROUP_NAME,
        "count_rust_t_mrwebhide_0cd386bb6d39f63f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cd386bb6d39f63f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cd386bb6d39f63f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cd386bb6d39f63f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cd386bb6d39f63f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cd386bb6d39f63f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cd386bb6d39f63f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cd386bb6d39f63f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cd386bb6d39f63f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cd386bb6d39f63f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cd386bb6d39f63f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cd386bb6d39f63f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cd386bb6d39f63f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cd386bb6d39f63f)]
    fn reference_0cd386bb6d39f63f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cd386bb6d39f63f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ea5565390d48d3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EA5565390D48D3E,
        GROUP_NAME,
        "count_rust_t_mrgrabber_0ea5565390d48d3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ea5565390d48d3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ea5565390d48d3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ea5565390d48d3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ea5565390d48d3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ea5565390d48d3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ea5565390d48d3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ea5565390d48d3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ea5565390d48d3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ea5565390d48d3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ea5565390d48d3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ea5565390d48d3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ea5565390d48d3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ea5565390d48d3e)]
    fn rust_0ea5565390d48d3e(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ea5565390d48d3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ea5565390d48d3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EA5565390D48D3E,
        GROUP_NAME,
        "count_rust_t_mrgrabber_0ea5565390d48d3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ea5565390d48d3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ea5565390d48d3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ea5565390d48d3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ea5565390d48d3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ea5565390d48d3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ea5565390d48d3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ea5565390d48d3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ea5565390d48d3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ea5565390d48d3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ea5565390d48d3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ea5565390d48d3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ea5565390d48d3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ea5565390d48d3e)]
    fn reference_0ea5565390d48d3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ea5565390d48d3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f4f4e17b73966b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F4F4E17B73966B0,
        GROUP_NAME,
        "count_rust_u_nitbinder_0f4f4e17b73966b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f4f4e17b73966b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f4f4e17b73966b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f4f4e17b73966b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f4f4e17b73966b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f4f4e17b73966b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f4f4e17b73966b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f4f4e17b73966b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f4f4e17b73966b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f4f4e17b73966b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f4f4e17b73966b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f4f4e17b73966b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f4f4e17b73966b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f4f4e17b73966b0)]
    fn rust_0f4f4e17b73966b0(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f4f4e17b73966b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f4f4e17b73966b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F4F4E17B73966B0,
        GROUP_NAME,
        "count_rust_u_nitbinder_0f4f4e17b73966b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f4f4e17b73966b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f4f4e17b73966b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f4f4e17b73966b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f4f4e17b73966b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f4f4e17b73966b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f4f4e17b73966b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f4f4e17b73966b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f4f4e17b73966b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f4f4e17b73966b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f4f4e17b73966b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f4f4e17b73966b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f4f4e17b73966b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f4f4e17b73966b0)]
    fn reference_0f4f4e17b73966b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f4f4e17b73966b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f5d2892d860c8a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F5D2892D860C8A4,
        GROUP_NAME,
        "count_rust_s_111o00000000_dat_0f5d2892d860c8a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f5d2892d860c8a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f5d2892d860c8a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f5d2892d860c8a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f5d2892d860c8a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f5d2892d860c8a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f5d2892d860c8a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f5d2892d860c8a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f5d2892d860c8a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f5d2892d860c8a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f5d2892d860c8a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f5d2892d860c8a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f5d2892d860c8a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f5d2892d860c8a4)]
    fn rust_0f5d2892d860c8a4(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f5d2892d860c8a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f5d2892d860c8a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F5D2892D860C8A4,
        GROUP_NAME,
        "count_rust_s_111o00000000_dat_0f5d2892d860c8a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f5d2892d860c8a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f5d2892d860c8a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f5d2892d860c8a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f5d2892d860c8a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f5d2892d860c8a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f5d2892d860c8a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f5d2892d860c8a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f5d2892d860c8a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f5d2892d860c8a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f5d2892d860c8a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f5d2892d860c8a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f5d2892d860c8a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f5d2892d860c8a4)]
    fn reference_0f5d2892d860c8a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f5d2892d860c8a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f73d069f8888537(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F73D069F8888537,
        GROUP_NAME,
        "count_rust_g_et_username_0f73d069f8888537"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f73d069f8888537)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f73d069f8888537)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f73d069f8888537)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f73d069f8888537)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f73d069f8888537)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f73d069f8888537)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f73d069f8888537)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f73d069f8888537)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f73d069f8888537)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f73d069f8888537)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f73d069f8888537)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f73d069f8888537)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f73d069f8888537)]
    fn rust_0f73d069f8888537(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f73d069f8888537"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f73d069f8888537(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F73D069F8888537,
        GROUP_NAME,
        "count_rust_g_et_username_0f73d069f8888537"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f73d069f8888537)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f73d069f8888537)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f73d069f8888537)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f73d069f8888537)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f73d069f8888537)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f73d069f8888537)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f73d069f8888537)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f73d069f8888537)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f73d069f8888537)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f73d069f8888537)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f73d069f8888537)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f73d069f8888537)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f73d069f8888537)]
    fn reference_0f73d069f8888537(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f73d069f8888537"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_117b5d9894200813(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_117B5D9894200813,
        GROUP_NAME,
        "count_rust_g_et_lastwritetime_117b5d9894200813"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_117b5d9894200813)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_117b5d9894200813)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_117b5d9894200813)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_117b5d9894200813)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_117b5d9894200813)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_117b5d9894200813)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_117b5d9894200813)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_117b5d9894200813)]
    #[bench::space_run(args = (8usize), setup = setup_rust_117b5d9894200813)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_117b5d9894200813)]
    #[bench::alternating(args = (10usize), setup = setup_rust_117b5d9894200813)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_117b5d9894200813)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_117b5d9894200813)]
    fn rust_117b5d9894200813(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_117b5d9894200813"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_117b5d9894200813(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_117B5D9894200813,
        GROUP_NAME,
        "count_rust_g_et_lastwritetime_117b5d9894200813"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_117b5d9894200813)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_117b5d9894200813)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_117b5d9894200813)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_117b5d9894200813)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_117b5d9894200813)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_117b5d9894200813)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_117b5d9894200813)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_117b5d9894200813)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_117b5d9894200813)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_117b5d9894200813)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_117b5d9894200813)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_117b5d9894200813)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_117b5d9894200813)]
    fn reference_117b5d9894200813(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_117b5d9894200813"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1549664f2773b70b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1549664F2773B70B,
        GROUP_NAME,
        "count_rust_t_mrblink_1549664f2773b70b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1549664f2773b70b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1549664f2773b70b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1549664f2773b70b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1549664f2773b70b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1549664f2773b70b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1549664f2773b70b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1549664f2773b70b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1549664f2773b70b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1549664f2773b70b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1549664f2773b70b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1549664f2773b70b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1549664f2773b70b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1549664f2773b70b)]
    fn rust_1549664f2773b70b(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1549664f2773b70b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1549664f2773b70b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1549664F2773B70B,
        GROUP_NAME,
        "count_rust_t_mrblink_1549664f2773b70b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1549664f2773b70b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1549664f2773b70b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1549664f2773b70b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1549664f2773b70b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1549664f2773b70b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1549664f2773b70b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1549664f2773b70b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1549664f2773b70b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1549664f2773b70b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1549664f2773b70b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1549664f2773b70b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1549664f2773b70b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1549664f2773b70b)]
    fn reference_1549664f2773b70b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1549664f2773b70b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17bc35d739a18dbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17BC35D739A18DBB,
        GROUP_NAME,
        "count_rust_u_pdating_cpu_microcode_17bc35d739a18dbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17bc35d739a18dbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17bc35d739a18dbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17bc35d739a18dbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17bc35d739a18dbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17bc35d739a18dbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17bc35d739a18dbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17bc35d739a18dbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17bc35d739a18dbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17bc35d739a18dbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17bc35d739a18dbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17bc35d739a18dbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17bc35d739a18dbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17bc35d739a18dbb)]
    fn rust_17bc35d739a18dbb(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17bc35d739a18dbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17bc35d739a18dbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17BC35D739A18DBB,
        GROUP_NAME,
        "count_rust_u_pdating_cpu_microcode_17bc35d739a18dbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17bc35d739a18dbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17bc35d739a18dbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17bc35d739a18dbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17bc35d739a18dbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17bc35d739a18dbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17bc35d739a18dbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17bc35d739a18dbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17bc35d739a18dbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17bc35d739a18dbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17bc35d739a18dbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17bc35d739a18dbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17bc35d739a18dbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17bc35d739a18dbb)]
    fn reference_17bc35d739a18dbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17bc35d739a18dbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18d8f06197952433(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18D8F06197952433,
        GROUP_NAME,
        "count_rust_android_honeycomb_18d8f06197952433"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18d8f06197952433)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18d8f06197952433)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18d8f06197952433)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18d8f06197952433)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18d8f06197952433)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18d8f06197952433)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18d8f06197952433)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18d8f06197952433)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18d8f06197952433)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18d8f06197952433)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18d8f06197952433)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18d8f06197952433)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18d8f06197952433)]
    fn rust_18d8f06197952433(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18d8f06197952433"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18d8f06197952433(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18D8F06197952433,
        GROUP_NAME,
        "count_rust_android_honeycomb_18d8f06197952433"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18d8f06197952433)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18d8f06197952433)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18d8f06197952433)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18d8f06197952433)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18d8f06197952433)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18d8f06197952433)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18d8f06197952433)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18d8f06197952433)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18d8f06197952433)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18d8f06197952433)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18d8f06197952433)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18d8f06197952433)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18d8f06197952433)]
    fn reference_18d8f06197952433(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18d8f06197952433"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19cf2b54edd70c40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19CF2B54EDD70C40,
        GROUP_NAME,
        "count_rust_t_mrcrazy_19cf2b54edd70c40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19cf2b54edd70c40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19cf2b54edd70c40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19cf2b54edd70c40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19cf2b54edd70c40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19cf2b54edd70c40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19cf2b54edd70c40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19cf2b54edd70c40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19cf2b54edd70c40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19cf2b54edd70c40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19cf2b54edd70c40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19cf2b54edd70c40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19cf2b54edd70c40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19cf2b54edd70c40)]
    fn rust_19cf2b54edd70c40(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19cf2b54edd70c40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19cf2b54edd70c40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19CF2B54EDD70C40,
        GROUP_NAME,
        "count_rust_t_mrcrazy_19cf2b54edd70c40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19cf2b54edd70c40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19cf2b54edd70c40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19cf2b54edd70c40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19cf2b54edd70c40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19cf2b54edd70c40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19cf2b54edd70c40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19cf2b54edd70c40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19cf2b54edd70c40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19cf2b54edd70c40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19cf2b54edd70c40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19cf2b54edd70c40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19cf2b54edd70c40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19cf2b54edd70c40)]
    fn reference_19cf2b54edd70c40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19cf2b54edd70c40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a3ac726a6f9b318(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A3AC726A6F9B318,
        GROUP_NAME,
        "count_rust_u_rl_password_type_1a3ac726a6f9b318"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a3ac726a6f9b318)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a3ac726a6f9b318)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a3ac726a6f9b318)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a3ac726a6f9b318)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a3ac726a6f9b318)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a3ac726a6f9b318)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a3ac726a6f9b318)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a3ac726a6f9b318)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a3ac726a6f9b318)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a3ac726a6f9b318)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a3ac726a6f9b318)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a3ac726a6f9b318)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a3ac726a6f9b318)]
    fn rust_1a3ac726a6f9b318(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a3ac726a6f9b318"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a3ac726a6f9b318(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A3AC726A6F9B318,
        GROUP_NAME,
        "count_rust_u_rl_password_type_1a3ac726a6f9b318"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a3ac726a6f9b318)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a3ac726a6f9b318)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a3ac726a6f9b318)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a3ac726a6f9b318)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a3ac726a6f9b318)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a3ac726a6f9b318)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a3ac726a6f9b318)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a3ac726a6f9b318)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a3ac726a6f9b318)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a3ac726a6f9b318)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a3ac726a6f9b318)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a3ac726a6f9b318)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a3ac726a6f9b318)]
    fn reference_1a3ac726a6f9b318(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a3ac726a6f9b318"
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
                criterion::BenchmarkId::new(RUST_EC9ED26328069630.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec9ed26328069630(regime);
                    bencher.iter(|| rust_ec9ed26328069630(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC9ED26328069630.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec9ed26328069630(regime);
                    bencher.iter(|| reference_ec9ed26328069630(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65F527B1F35FCBF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65f527b1f35fcbf9(regime);
                    bencher.iter(|| rust_65f527b1f35fcbf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65F527B1F35FCBF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65f527b1f35fcbf9(regime);
                    bencher.iter(|| reference_65f527b1f35fcbf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A099485D25EBA27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a099485d25eba27(regime);
                    bencher.iter(|| rust_1a099485d25eba27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A099485D25EBA27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a099485d25eba27(regime);
                    bencher.iter(|| reference_1a099485d25eba27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E8587DD7C89704B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e8587dd7c89704b(regime);
                    bencher.iter(|| rust_1e8587dd7c89704b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E8587DD7C89704B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e8587dd7c89704b(regime);
                    bencher.iter(|| reference_1e8587dd7c89704b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA2D109EF14E3015.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa2d109ef14e3015(regime);
                    bencher.iter(|| rust_fa2d109ef14e3015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA2D109EF14E3015.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa2d109ef14e3015(regime);
                    bencher.iter(|| reference_fa2d109ef14e3015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D17A2766EFF2A05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d17a2766eff2a05(regime);
                    bencher.iter(|| rust_3d17a2766eff2a05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D17A2766EFF2A05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d17a2766eff2a05(regime);
                    bencher.iter(|| reference_3d17a2766eff2a05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6C9137C44958653.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6c9137c44958653(regime);
                    bencher.iter(|| rust_f6c9137c44958653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6C9137C44958653.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6c9137c44958653(regime);
                    bencher.iter(|| reference_f6c9137c44958653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFE6D3A91043BB32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffe6d3a91043bb32(regime);
                    bencher.iter(|| rust_ffe6d3a91043bb32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFE6D3A91043BB32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffe6d3a91043bb32(regime);
                    bencher.iter(|| reference_ffe6d3a91043bb32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7B8EB73EEC1E448.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7b8eb73eec1e448(regime);
                    bencher.iter(|| rust_e7b8eb73eec1e448(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7B8EB73EEC1E448.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7b8eb73eec1e448(regime);
                    bencher.iter(|| reference_e7b8eb73eec1e448(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_281E95337EF174BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_281e95337ef174be(regime);
                    bencher.iter(|| rust_281e95337ef174be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_281E95337EF174BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_281e95337ef174be(regime);
                    bencher.iter(|| reference_281e95337ef174be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_536233A9C4816164.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_536233a9c4816164(regime);
                    bencher.iter(|| rust_536233a9c4816164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_536233A9C4816164.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_536233a9c4816164(regime);
                    bencher.iter(|| reference_536233a9c4816164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CA7C3B6969C6DBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ca7c3b6969c6dbc(regime);
                    bencher.iter(|| rust_5ca7c3b6969c6dbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CA7C3B6969C6DBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ca7c3b6969c6dbc(regime);
                    bencher.iter(|| reference_5ca7c3b6969c6dbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACFDC9AEF82913DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acfdc9aef82913dc(regime);
                    bencher.iter(|| rust_acfdc9aef82913dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACFDC9AEF82913DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acfdc9aef82913dc(regime);
                    bencher.iter(|| reference_acfdc9aef82913dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_003CF0AD44B396EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_003cf0ad44b396ee(regime);
                    bencher.iter(|| rust_003cf0ad44b396ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_003CF0AD44B396EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_003cf0ad44b396ee(regime);
                    bencher.iter(|| reference_003cf0ad44b396ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_017A8EDDF16F2517.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_017a8eddf16f2517(regime);
                    bencher.iter(|| rust_017a8eddf16f2517(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_017A8EDDF16F2517.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_017a8eddf16f2517(regime);
                    bencher.iter(|| reference_017a8eddf16f2517(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03AD10EFE10C09C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03ad10efe10c09c1(regime);
                    bencher.iter(|| rust_03ad10efe10c09c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03AD10EFE10C09C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03ad10efe10c09c1(regime);
                    bencher.iter(|| reference_03ad10efe10c09c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05AE0078CECA776A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05ae0078ceca776a(regime);
                    bencher.iter(|| rust_05ae0078ceca776a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05AE0078CECA776A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05ae0078ceca776a(regime);
                    bencher.iter(|| reference_05ae0078ceca776a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_060EEC38707F8043.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_060eec38707f8043(regime);
                    bencher.iter(|| rust_060eec38707f8043(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_060EEC38707F8043.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_060eec38707f8043(regime);
                    bencher.iter(|| reference_060eec38707f8043(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_096D44FDD37293B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_096d44fdd37293b2(regime);
                    bencher.iter(|| rust_096d44fdd37293b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_096D44FDD37293B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_096d44fdd37293b2(regime);
                    bencher.iter(|| reference_096d44fdd37293b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09CC6907C5285693.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09cc6907c5285693(regime);
                    bencher.iter(|| rust_09cc6907c5285693(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09CC6907C5285693.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09cc6907c5285693(regime);
                    bencher.iter(|| reference_09cc6907c5285693(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A98B56523F96557.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a98b56523f96557(regime);
                    bencher.iter(|| rust_0a98b56523f96557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A98B56523F96557.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a98b56523f96557(regime);
                    bencher.iter(|| reference_0a98b56523f96557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CD386BB6D39F63F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cd386bb6d39f63f(regime);
                    bencher.iter(|| rust_0cd386bb6d39f63f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CD386BB6D39F63F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cd386bb6d39f63f(regime);
                    bencher.iter(|| reference_0cd386bb6d39f63f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EA5565390D48D3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ea5565390d48d3e(regime);
                    bencher.iter(|| rust_0ea5565390d48d3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EA5565390D48D3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ea5565390d48d3e(regime);
                    bencher.iter(|| reference_0ea5565390d48d3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F4F4E17B73966B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f4f4e17b73966b0(regime);
                    bencher.iter(|| rust_0f4f4e17b73966b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F4F4E17B73966B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f4f4e17b73966b0(regime);
                    bencher.iter(|| reference_0f4f4e17b73966b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F5D2892D860C8A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f5d2892d860c8a4(regime);
                    bencher.iter(|| rust_0f5d2892d860c8a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F5D2892D860C8A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f5d2892d860c8a4(regime);
                    bencher.iter(|| reference_0f5d2892d860c8a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F73D069F8888537.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f73d069f8888537(regime);
                    bencher.iter(|| rust_0f73d069f8888537(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F73D069F8888537.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f73d069f8888537(regime);
                    bencher.iter(|| reference_0f73d069f8888537(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_117B5D9894200813.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_117b5d9894200813(regime);
                    bencher.iter(|| rust_117b5d9894200813(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_117B5D9894200813.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_117b5d9894200813(regime);
                    bencher.iter(|| reference_117b5d9894200813(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1549664F2773B70B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1549664f2773b70b(regime);
                    bencher.iter(|| rust_1549664f2773b70b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1549664F2773B70B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1549664f2773b70b(regime);
                    bencher.iter(|| reference_1549664f2773b70b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17BC35D739A18DBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17bc35d739a18dbb(regime);
                    bencher.iter(|| rust_17bc35d739a18dbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17BC35D739A18DBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17bc35d739a18dbb(regime);
                    bencher.iter(|| reference_17bc35d739a18dbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18D8F06197952433.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18d8f06197952433(regime);
                    bencher.iter(|| rust_18d8f06197952433(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18D8F06197952433.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18d8f06197952433(regime);
                    bencher.iter(|| reference_18d8f06197952433(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19CF2B54EDD70C40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19cf2b54edd70c40(regime);
                    bencher.iter(|| rust_19cf2b54edd70c40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19CF2B54EDD70C40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19cf2b54edd70c40(regime);
                    bencher.iter(|| reference_19cf2b54edd70c40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A3AC726A6F9B318.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a3ac726a6f9b318(regime);
                    bencher.iter(|| rust_1a3ac726a6f9b318(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A3AC726A6F9B318.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a3ac726a6f9b318(regime);
                    bencher.iter(|| reference_1a3ac726a6f9b318(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_EC9ED26328069630 , REFERENCE_EC9ED26328069630 , RUST_65F527B1F35FCBF9 , REFERENCE_65F527B1F35FCBF9 , RUST_1A099485D25EBA27 , REFERENCE_1A099485D25EBA27 , RUST_1E8587DD7C89704B , REFERENCE_1E8587DD7C89704B , RUST_FA2D109EF14E3015 , REFERENCE_FA2D109EF14E3015 , RUST_3D17A2766EFF2A05 , REFERENCE_3D17A2766EFF2A05 , RUST_F6C9137C44958653 , REFERENCE_F6C9137C44958653 , RUST_FFE6D3A91043BB32 , REFERENCE_FFE6D3A91043BB32 , RUST_E7B8EB73EEC1E448 , REFERENCE_E7B8EB73EEC1E448 , RUST_281E95337EF174BE , REFERENCE_281E95337EF174BE , RUST_536233A9C4816164 , REFERENCE_536233A9C4816164 , RUST_5CA7C3B6969C6DBC , REFERENCE_5CA7C3B6969C6DBC , RUST_ACFDC9AEF82913DC , REFERENCE_ACFDC9AEF82913DC , RUST_003CF0AD44B396EE , REFERENCE_003CF0AD44B396EE , RUST_017A8EDDF16F2517 , REFERENCE_017A8EDDF16F2517 , RUST_03AD10EFE10C09C1 , REFERENCE_03AD10EFE10C09C1 , RUST_05AE0078CECA776A , REFERENCE_05AE0078CECA776A , RUST_060EEC38707F8043 , REFERENCE_060EEC38707F8043 , RUST_096D44FDD37293B2 , REFERENCE_096D44FDD37293B2 , RUST_09CC6907C5285693 , REFERENCE_09CC6907C5285693 , RUST_0A98B56523F96557 , REFERENCE_0A98B56523F96557 , RUST_0CD386BB6D39F63F , REFERENCE_0CD386BB6D39F63F , RUST_0EA5565390D48D3E , REFERENCE_0EA5565390D48D3E , RUST_0F4F4E17B73966B0 , REFERENCE_0F4F4E17B73966B0 , RUST_0F5D2892D860C8A4 , REFERENCE_0F5D2892D860C8A4 , RUST_0F73D069F8888537 , REFERENCE_0F73D069F8888537 , RUST_117B5D9894200813 , REFERENCE_117B5D9894200813 , RUST_1549664F2773B70B , REFERENCE_1549664F2773B70B , RUST_17BC35D739A18DBB , REFERENCE_17BC35D739A18DBB , RUST_18D8F06197952433 , REFERENCE_18D8F06197952433 , RUST_19CF2B54EDD70C40 , REFERENCE_19CF2B54EDD70C40 , RUST_1A3AC726A6F9B318 , REFERENCE_1A3AC726A6F9B318] , } , } ,);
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
