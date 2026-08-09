//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_literal_ascii_000";
regexity::regex!(Native0, "\\/OpenAction", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\/OpenAction", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "Global\\\\\\{A48F1A32\\-A340\\-11D0\\-BC6B\\-00A0C903%\\.04X\\}",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "Global\\\\\\{A48F1A32\\-A340\\-11D0\\-BC6B\\-00A0C903%\\.04X\\}",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "warning: please see https://github\\.com/whitequark/parser#compatibility-with-ruby-mri\\.",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "warning: please see https://github\\.com/whitequark/parser#compatibility-with-ruby-mri\\.",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "Superhuman", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "Superhuman", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "module=recordings", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "module=recordings", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\/EmbeddedFiles", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\/EmbeddedFiles", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\- About to call init routine at %p",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\- About to call init routine at %p",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\/scomma Firefox\\.base", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\/scomma Firefox\\.base", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "ftp\\.gnome\\.org/pub/GNOME/sources",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "ftp\\.gnome\\.org/pub/GNOME/sources", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\- Calling init routine at %p", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\- Calling init routine at %p", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "ArcGIS Client Using WinInet", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "ArcGIS Client Using WinInet", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "CreationDate \\(D:20101015142358\\)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "CreationDate \\(D:20101015142358\\)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "Mac_PowerPC", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "Mac_PowerPC", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\- Browser activity \\(IE\\)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\- Browser activity \\(IE\\)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\/OpenAction ", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\/OpenAction ", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\(x86_64-redhat-linux-gnu\\)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\(x86_64-redhat-linux-gnu\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\$\\(mms\\$target_name\\)\\$\\(O\\)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\$\\(mms\\$target_name\\)\\$\\(O\\)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\(linux-gnu\\)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\(linux-gnu\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\.swrite", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\.swrite", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "Series40;", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "Series40;", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "SunOS", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "SunOS", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\/JavaScript", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\/JavaScript", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "via ggpht\\.com GoogleImageProxy", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "via ggpht\\.com GoogleImageProxy", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "iPhone", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "iPhone", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "linux", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "linux", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "Producer \\(Scribus PDF Library", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "Producer \\(Scribus PDF Library", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\\\\\\\\\\\\\\\\\.\\\\\\\\driverw",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\\\\\\\\\\\\\\\\\.\\\\\\\\driverw", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "compatible; monitis", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "compatible; monitis", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "; thor Build/", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "; thor Build/", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "Mac OS", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "Mac OS", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\.dll", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\.dll", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "PLAYSTATION 3", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "PLAYSTATION 3", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6833usize,
        id: "030de963dd0b34ae",
        pattern: "\\/OpenAction",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 4866usize,
        id: "0b539b3771e42bf6",
        pattern: "Global\\\\\\{A48F1A32\\-A340\\-11D0\\-BC6B\\-00A0C903%\\.04X\\}",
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
        index: 13902usize,
        id: "0ce48c23d037122d",
        pattern: "warning: please see https://github\\.com/whitequark/parser#compatibility-with-ruby-mri\\.",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/warnings.rb",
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
        index: 5178usize,
        id: "121ce03257e2057d",
        pattern: "Superhuman",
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
        index: 13559usize,
        id: "1350b898389b90d8",
        pattern: "module=recordings",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/FreePBX_13_14_rce/FreePBX_13_14_rce.rules",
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
        index: 6822usize,
        id: "17b5d76ed753bab1",
        pattern: "\\/EmbeddedFiles",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 6584usize,
        id: "195500645d19099c",
        pattern: "\\- About to call init routine at %p",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 6894usize,
        id: "1a5148634a39e2ae",
        pattern: "\\/scomma Firefox\\.base",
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
        index: 13306usize,
        id: "1b92f741598d9d89",
        pattern: "ftp\\.gnome\\.org/pub/GNOME/sources",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula_auditor.rb",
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
        index: 6587usize,
        id: "1c79cfa0de265fb2",
        pattern: "\\- Calling init routine at %p",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 4631usize,
        id: "29eb4eddf03aeb67",
        pattern: "ArcGIS Client Using WinInet",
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
        index: 4789usize,
        id: "2d1f0293fafb111e",
        pattern: "CreationDate \\(D:20101015142358\\)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 4963usize,
        id: "3298ef082a929d23",
        pattern: "Mac_PowerPC",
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
        index: 6586usize,
        id: "35a085b3cfb54d9c",
        pattern: "\\- Browser activity \\(IE\\)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 6834usize,
        id: "3bd822b09a0a4d4a",
        pattern: "\\/OpenAction ",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 6548usize,
        id: "3f80cd7a63167c9e",
        pattern: "\\(x86_64-redhat-linux-gnu\\)",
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
        index: 6296usize,
        id: "407c5c3888d87414",
        pattern: "\\$\\(mms\\$target_name\\)\\$\\(O\\)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/vms/mms2make.pl",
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
        index: 6544usize,
        id: "4309cb397717cea7",
        pattern: "\\(linux-gnu\\)",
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
        index: 6774usize,
        id: "43dd74e5308f5b83",
        pattern: "\\.swrite",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 5157usize,
        id: "4ec1d6550442b35d",
        pattern: "Series40;",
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
        index: 5177usize,
        id: "4fd08f1aed298e5b",
        pattern: "SunOS",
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
        index: 6829usize,
        id: "505ca9fd832c0c8f",
        pattern: "\\/JavaScript",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 13890usize,
        id: "53bb053d95d5d744",
        pattern: "via ggpht\\.com GoogleImageProxy",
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
        index: 13443usize,
        id: "57ebbce2de789f80",
        pattern: "iPhone",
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
        index: 13520usize,
        id: "5cad04a9f1a5d05d",
        pattern: "linux",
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
        index: 5086usize,
        id: "60d34eee38a3dae9",
        pattern: "Producer \\(Scribus PDF Library",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 7533usize,
        id: "6578a8307b5e1476",
        pattern: "\\\\\\\\\\\\\\\\\\.\\\\\\\\driverw",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 13159usize,
        id: "6734a52953c062bb",
        pattern: "compatible; monitis",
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
        index: 3777usize,
        id: "68a6cf6d8165640c",
        pattern: "; thor Build/",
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
        index: 4960usize,
        id: "698426baf77b0712",
        pattern: "Mac OS",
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
        index: 6726usize,
        id: "6a38b2a4c7d5fbf1",
        pattern: "\\.dll",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_PoetRATDoc.yar",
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
        index: 5054usize,
        id: "6badc6ed94588138",
        pattern: "PLAYSTATION 3",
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
    fn setup_rust_030de963dd0b34ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_030DE963DD0B34AE,
        GROUP_NAME,
        "count_rust_openaction_030de963dd0b34ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_030de963dd0b34ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_030de963dd0b34ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_030de963dd0b34ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_030de963dd0b34ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_030de963dd0b34ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_030de963dd0b34ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_030de963dd0b34ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_030de963dd0b34ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_030de963dd0b34ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_030de963dd0b34ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_030de963dd0b34ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_030de963dd0b34ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_030de963dd0b34ae)]
    fn rust_030de963dd0b34ae(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_030de963dd0b34ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_030de963dd0b34ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_030DE963DD0B34AE,
        GROUP_NAME,
        "count_rust_openaction_030de963dd0b34ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_030de963dd0b34ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_030de963dd0b34ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_030de963dd0b34ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_030de963dd0b34ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_030de963dd0b34ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_030de963dd0b34ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_030de963dd0b34ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_030de963dd0b34ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_030de963dd0b34ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_030de963dd0b34ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_030de963dd0b34ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_030de963dd0b34ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_030de963dd0b34ae)]
    fn reference_030de963dd0b34ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_030de963dd0b34ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b539b3771e42bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B539B3771E42BF6,
        GROUP_NAME,
        "count_rust_global_a48f1a32_a340_11d0_0b539b3771e42bf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b539b3771e42bf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b539b3771e42bf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b539b3771e42bf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b539b3771e42bf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b539b3771e42bf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b539b3771e42bf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b539b3771e42bf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b539b3771e42bf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b539b3771e42bf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b539b3771e42bf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b539b3771e42bf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b539b3771e42bf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b539b3771e42bf6)]
    fn rust_0b539b3771e42bf6(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b539b3771e42bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b539b3771e42bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B539B3771E42BF6,
        GROUP_NAME,
        "count_rust_global_a48f1a32_a340_11d0_0b539b3771e42bf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b539b3771e42bf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b539b3771e42bf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b539b3771e42bf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b539b3771e42bf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b539b3771e42bf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b539b3771e42bf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b539b3771e42bf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b539b3771e42bf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b539b3771e42bf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b539b3771e42bf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b539b3771e42bf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b539b3771e42bf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b539b3771e42bf6)]
    fn reference_0b539b3771e42bf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b539b3771e42bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ce48c23d037122d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CE48C23D037122D,
        GROUP_NAME,
        "count_rust_warning_please_see_https_0ce48c23d037122d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ce48c23d037122d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ce48c23d037122d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ce48c23d037122d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ce48c23d037122d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ce48c23d037122d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ce48c23d037122d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ce48c23d037122d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ce48c23d037122d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ce48c23d037122d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ce48c23d037122d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ce48c23d037122d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ce48c23d037122d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ce48c23d037122d)]
    fn rust_0ce48c23d037122d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ce48c23d037122d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ce48c23d037122d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CE48C23D037122D,
        GROUP_NAME,
        "count_rust_warning_please_see_https_0ce48c23d037122d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ce48c23d037122d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ce48c23d037122d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ce48c23d037122d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ce48c23d037122d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ce48c23d037122d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ce48c23d037122d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ce48c23d037122d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ce48c23d037122d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ce48c23d037122d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ce48c23d037122d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ce48c23d037122d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ce48c23d037122d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ce48c23d037122d)]
    fn reference_0ce48c23d037122d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ce48c23d037122d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_121ce03257e2057d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_121CE03257E2057D,
        GROUP_NAME,
        "count_rust_superhuman_121ce03257e2057d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_121ce03257e2057d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_121ce03257e2057d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_121ce03257e2057d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_121ce03257e2057d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_121ce03257e2057d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_121ce03257e2057d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_121ce03257e2057d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_121ce03257e2057d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_121ce03257e2057d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_121ce03257e2057d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_121ce03257e2057d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_121ce03257e2057d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_121ce03257e2057d)]
    fn rust_121ce03257e2057d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_121ce03257e2057d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_121ce03257e2057d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_121CE03257E2057D,
        GROUP_NAME,
        "count_rust_superhuman_121ce03257e2057d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_121ce03257e2057d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_121ce03257e2057d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_121ce03257e2057d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_121ce03257e2057d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_121ce03257e2057d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_121ce03257e2057d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_121ce03257e2057d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_121ce03257e2057d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_121ce03257e2057d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_121ce03257e2057d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_121ce03257e2057d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_121ce03257e2057d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_121ce03257e2057d)]
    fn reference_121ce03257e2057d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_121ce03257e2057d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1350b898389b90d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1350B898389B90D8,
        GROUP_NAME,
        "count_rust_module_recordings_1350b898389b90d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1350b898389b90d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1350b898389b90d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1350b898389b90d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1350b898389b90d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1350b898389b90d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1350b898389b90d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1350b898389b90d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1350b898389b90d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1350b898389b90d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1350b898389b90d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1350b898389b90d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1350b898389b90d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1350b898389b90d8)]
    fn rust_1350b898389b90d8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1350b898389b90d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1350b898389b90d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1350B898389B90D8,
        GROUP_NAME,
        "count_rust_module_recordings_1350b898389b90d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1350b898389b90d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1350b898389b90d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1350b898389b90d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1350b898389b90d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1350b898389b90d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1350b898389b90d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1350b898389b90d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1350b898389b90d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1350b898389b90d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1350b898389b90d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1350b898389b90d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1350b898389b90d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1350b898389b90d8)]
    fn reference_1350b898389b90d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1350b898389b90d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17b5d76ed753bab1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17B5D76ED753BAB1,
        GROUP_NAME,
        "count_rust_embeddedfiles_17b5d76ed753bab1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17b5d76ed753bab1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17b5d76ed753bab1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17b5d76ed753bab1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17b5d76ed753bab1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17b5d76ed753bab1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17b5d76ed753bab1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17b5d76ed753bab1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17b5d76ed753bab1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17b5d76ed753bab1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17b5d76ed753bab1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17b5d76ed753bab1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17b5d76ed753bab1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17b5d76ed753bab1)]
    fn rust_17b5d76ed753bab1(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17b5d76ed753bab1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17b5d76ed753bab1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17B5D76ED753BAB1,
        GROUP_NAME,
        "count_rust_embeddedfiles_17b5d76ed753bab1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17b5d76ed753bab1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17b5d76ed753bab1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17b5d76ed753bab1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17b5d76ed753bab1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17b5d76ed753bab1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17b5d76ed753bab1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17b5d76ed753bab1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17b5d76ed753bab1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17b5d76ed753bab1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17b5d76ed753bab1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17b5d76ed753bab1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17b5d76ed753bab1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17b5d76ed753bab1)]
    fn reference_17b5d76ed753bab1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17b5d76ed753bab1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_195500645d19099c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_195500645D19099C,
        GROUP_NAME,
        "count_rust_about_to_call_init_195500645d19099c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_195500645d19099c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_195500645d19099c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_195500645d19099c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_195500645d19099c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_195500645d19099c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_195500645d19099c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_195500645d19099c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_195500645d19099c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_195500645d19099c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_195500645d19099c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_195500645d19099c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_195500645d19099c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_195500645d19099c)]
    fn rust_195500645d19099c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_195500645d19099c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_195500645d19099c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_195500645D19099C,
        GROUP_NAME,
        "count_rust_about_to_call_init_195500645d19099c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_195500645d19099c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_195500645d19099c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_195500645d19099c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_195500645d19099c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_195500645d19099c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_195500645d19099c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_195500645d19099c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_195500645d19099c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_195500645d19099c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_195500645d19099c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_195500645d19099c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_195500645d19099c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_195500645d19099c)]
    fn reference_195500645d19099c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_195500645d19099c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a5148634a39e2ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A5148634A39E2AE,
        GROUP_NAME,
        "count_rust_scomma_firefox_base_1a5148634a39e2ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a5148634a39e2ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a5148634a39e2ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a5148634a39e2ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a5148634a39e2ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a5148634a39e2ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a5148634a39e2ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a5148634a39e2ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a5148634a39e2ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a5148634a39e2ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a5148634a39e2ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a5148634a39e2ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a5148634a39e2ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a5148634a39e2ae)]
    fn rust_1a5148634a39e2ae(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a5148634a39e2ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a5148634a39e2ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A5148634A39E2AE,
        GROUP_NAME,
        "count_rust_scomma_firefox_base_1a5148634a39e2ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a5148634a39e2ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a5148634a39e2ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a5148634a39e2ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a5148634a39e2ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a5148634a39e2ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a5148634a39e2ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a5148634a39e2ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a5148634a39e2ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a5148634a39e2ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a5148634a39e2ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a5148634a39e2ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a5148634a39e2ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a5148634a39e2ae)]
    fn reference_1a5148634a39e2ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a5148634a39e2ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b92f741598d9d89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B92F741598D9D89,
        GROUP_NAME,
        "count_rust_ftp_gnome_org_pub_1b92f741598d9d89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b92f741598d9d89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b92f741598d9d89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b92f741598d9d89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b92f741598d9d89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b92f741598d9d89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b92f741598d9d89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b92f741598d9d89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b92f741598d9d89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b92f741598d9d89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b92f741598d9d89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b92f741598d9d89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b92f741598d9d89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b92f741598d9d89)]
    fn rust_1b92f741598d9d89(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b92f741598d9d89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b92f741598d9d89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B92F741598D9D89,
        GROUP_NAME,
        "count_rust_ftp_gnome_org_pub_1b92f741598d9d89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b92f741598d9d89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b92f741598d9d89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b92f741598d9d89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b92f741598d9d89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b92f741598d9d89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b92f741598d9d89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b92f741598d9d89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b92f741598d9d89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b92f741598d9d89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b92f741598d9d89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b92f741598d9d89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b92f741598d9d89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b92f741598d9d89)]
    fn reference_1b92f741598d9d89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b92f741598d9d89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c79cfa0de265fb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C79CFA0DE265FB2,
        GROUP_NAME,
        "count_rust_calling_init_routine_at_1c79cfa0de265fb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c79cfa0de265fb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c79cfa0de265fb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c79cfa0de265fb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c79cfa0de265fb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c79cfa0de265fb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c79cfa0de265fb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c79cfa0de265fb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c79cfa0de265fb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c79cfa0de265fb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c79cfa0de265fb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c79cfa0de265fb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c79cfa0de265fb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c79cfa0de265fb2)]
    fn rust_1c79cfa0de265fb2(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c79cfa0de265fb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c79cfa0de265fb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C79CFA0DE265FB2,
        GROUP_NAME,
        "count_rust_calling_init_routine_at_1c79cfa0de265fb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c79cfa0de265fb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c79cfa0de265fb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c79cfa0de265fb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c79cfa0de265fb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c79cfa0de265fb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c79cfa0de265fb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c79cfa0de265fb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c79cfa0de265fb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c79cfa0de265fb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c79cfa0de265fb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c79cfa0de265fb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c79cfa0de265fb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c79cfa0de265fb2)]
    fn reference_1c79cfa0de265fb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c79cfa0de265fb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29eb4eddf03aeb67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29EB4EDDF03AEB67,
        GROUP_NAME,
        "count_rust_arcgis_client_using_wininet_29eb4eddf03aeb67"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29eb4eddf03aeb67)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29eb4eddf03aeb67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29eb4eddf03aeb67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29eb4eddf03aeb67)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29eb4eddf03aeb67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29eb4eddf03aeb67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29eb4eddf03aeb67)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29eb4eddf03aeb67)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29eb4eddf03aeb67)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29eb4eddf03aeb67)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29eb4eddf03aeb67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29eb4eddf03aeb67)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29eb4eddf03aeb67)]
    fn rust_29eb4eddf03aeb67(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29eb4eddf03aeb67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29eb4eddf03aeb67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29EB4EDDF03AEB67,
        GROUP_NAME,
        "count_rust_arcgis_client_using_wininet_29eb4eddf03aeb67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29eb4eddf03aeb67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29eb4eddf03aeb67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29eb4eddf03aeb67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29eb4eddf03aeb67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29eb4eddf03aeb67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29eb4eddf03aeb67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29eb4eddf03aeb67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29eb4eddf03aeb67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29eb4eddf03aeb67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29eb4eddf03aeb67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29eb4eddf03aeb67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29eb4eddf03aeb67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29eb4eddf03aeb67)]
    fn reference_29eb4eddf03aeb67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29eb4eddf03aeb67"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d1f0293fafb111e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D1F0293FAFB111E,
        GROUP_NAME,
        "count_rust_creationdate_d_2010101514235_2d1f0293fafb111e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d1f0293fafb111e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d1f0293fafb111e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d1f0293fafb111e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d1f0293fafb111e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d1f0293fafb111e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d1f0293fafb111e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d1f0293fafb111e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d1f0293fafb111e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d1f0293fafb111e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d1f0293fafb111e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d1f0293fafb111e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d1f0293fafb111e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d1f0293fafb111e)]
    fn rust_2d1f0293fafb111e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d1f0293fafb111e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d1f0293fafb111e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D1F0293FAFB111E,
        GROUP_NAME,
        "count_rust_creationdate_d_2010101514235_2d1f0293fafb111e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d1f0293fafb111e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d1f0293fafb111e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d1f0293fafb111e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d1f0293fafb111e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d1f0293fafb111e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d1f0293fafb111e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d1f0293fafb111e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d1f0293fafb111e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d1f0293fafb111e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d1f0293fafb111e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d1f0293fafb111e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d1f0293fafb111e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d1f0293fafb111e)]
    fn reference_2d1f0293fafb111e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d1f0293fafb111e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3298ef082a929d23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3298EF082A929D23,
        GROUP_NAME,
        "count_rust_mac_powerpc_3298ef082a929d23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3298ef082a929d23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3298ef082a929d23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3298ef082a929d23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3298ef082a929d23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3298ef082a929d23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3298ef082a929d23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3298ef082a929d23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3298ef082a929d23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3298ef082a929d23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3298ef082a929d23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3298ef082a929d23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3298ef082a929d23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3298ef082a929d23)]
    fn rust_3298ef082a929d23(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3298ef082a929d23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3298ef082a929d23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3298EF082A929D23,
        GROUP_NAME,
        "count_rust_mac_powerpc_3298ef082a929d23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3298ef082a929d23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3298ef082a929d23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3298ef082a929d23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3298ef082a929d23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3298ef082a929d23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3298ef082a929d23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3298ef082a929d23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3298ef082a929d23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3298ef082a929d23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3298ef082a929d23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3298ef082a929d23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3298ef082a929d23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3298ef082a929d23)]
    fn reference_3298ef082a929d23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3298ef082a929d23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35a085b3cfb54d9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35A085B3CFB54D9C,
        GROUP_NAME,
        "count_rust_browser_activity_ie_35a085b3cfb54d9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35a085b3cfb54d9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35a085b3cfb54d9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35a085b3cfb54d9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35a085b3cfb54d9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35a085b3cfb54d9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35a085b3cfb54d9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35a085b3cfb54d9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35a085b3cfb54d9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35a085b3cfb54d9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35a085b3cfb54d9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35a085b3cfb54d9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35a085b3cfb54d9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35a085b3cfb54d9c)]
    fn rust_35a085b3cfb54d9c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35a085b3cfb54d9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35a085b3cfb54d9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35A085B3CFB54D9C,
        GROUP_NAME,
        "count_rust_browser_activity_ie_35a085b3cfb54d9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35a085b3cfb54d9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35a085b3cfb54d9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35a085b3cfb54d9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35a085b3cfb54d9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35a085b3cfb54d9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35a085b3cfb54d9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35a085b3cfb54d9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35a085b3cfb54d9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35a085b3cfb54d9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35a085b3cfb54d9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35a085b3cfb54d9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35a085b3cfb54d9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35a085b3cfb54d9c)]
    fn reference_35a085b3cfb54d9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35a085b3cfb54d9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3bd822b09a0a4d4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3BD822B09A0A4D4A,
        GROUP_NAME,
        "count_rust_openaction_3bd822b09a0a4d4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3bd822b09a0a4d4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3bd822b09a0a4d4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3bd822b09a0a4d4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3bd822b09a0a4d4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3bd822b09a0a4d4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3bd822b09a0a4d4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3bd822b09a0a4d4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3bd822b09a0a4d4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3bd822b09a0a4d4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3bd822b09a0a4d4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3bd822b09a0a4d4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3bd822b09a0a4d4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3bd822b09a0a4d4a)]
    fn rust_3bd822b09a0a4d4a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3bd822b09a0a4d4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3bd822b09a0a4d4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3BD822B09A0A4D4A,
        GROUP_NAME,
        "count_rust_openaction_3bd822b09a0a4d4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3bd822b09a0a4d4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3bd822b09a0a4d4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3bd822b09a0a4d4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3bd822b09a0a4d4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3bd822b09a0a4d4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3bd822b09a0a4d4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3bd822b09a0a4d4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3bd822b09a0a4d4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3bd822b09a0a4d4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3bd822b09a0a4d4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3bd822b09a0a4d4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3bd822b09a0a4d4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3bd822b09a0a4d4a)]
    fn reference_3bd822b09a0a4d4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3bd822b09a0a4d4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f80cd7a63167c9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F80CD7A63167C9E,
        GROUP_NAME,
        "count_rust_x86_64_redhat_linux_3f80cd7a63167c9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f80cd7a63167c9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f80cd7a63167c9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f80cd7a63167c9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f80cd7a63167c9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f80cd7a63167c9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f80cd7a63167c9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f80cd7a63167c9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f80cd7a63167c9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f80cd7a63167c9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f80cd7a63167c9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f80cd7a63167c9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f80cd7a63167c9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f80cd7a63167c9e)]
    fn rust_3f80cd7a63167c9e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f80cd7a63167c9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f80cd7a63167c9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F80CD7A63167C9E,
        GROUP_NAME,
        "count_rust_x86_64_redhat_linux_3f80cd7a63167c9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f80cd7a63167c9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f80cd7a63167c9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f80cd7a63167c9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f80cd7a63167c9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f80cd7a63167c9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f80cd7a63167c9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f80cd7a63167c9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f80cd7a63167c9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f80cd7a63167c9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f80cd7a63167c9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f80cd7a63167c9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f80cd7a63167c9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f80cd7a63167c9e)]
    fn reference_3f80cd7a63167c9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f80cd7a63167c9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_407c5c3888d87414(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_407C5C3888D87414,
        GROUP_NAME,
        "count_rust_mms_target_name_o_407c5c3888d87414"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_407c5c3888d87414)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_407c5c3888d87414)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_407c5c3888d87414)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_407c5c3888d87414)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_407c5c3888d87414)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_407c5c3888d87414)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_407c5c3888d87414)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_407c5c3888d87414)]
    #[bench::space_run(args = (8usize), setup = setup_rust_407c5c3888d87414)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_407c5c3888d87414)]
    #[bench::alternating(args = (10usize), setup = setup_rust_407c5c3888d87414)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_407c5c3888d87414)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_407c5c3888d87414)]
    fn rust_407c5c3888d87414(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_407c5c3888d87414"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_407c5c3888d87414(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_407C5C3888D87414,
        GROUP_NAME,
        "count_rust_mms_target_name_o_407c5c3888d87414"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_407c5c3888d87414)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_407c5c3888d87414)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_407c5c3888d87414)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_407c5c3888d87414)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_407c5c3888d87414)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_407c5c3888d87414)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_407c5c3888d87414)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_407c5c3888d87414)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_407c5c3888d87414)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_407c5c3888d87414)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_407c5c3888d87414)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_407c5c3888d87414)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_407c5c3888d87414)]
    fn reference_407c5c3888d87414(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_407c5c3888d87414"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4309cb397717cea7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4309CB397717CEA7,
        GROUP_NAME,
        "count_rust_linux_gnu_4309cb397717cea7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4309cb397717cea7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4309cb397717cea7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4309cb397717cea7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4309cb397717cea7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4309cb397717cea7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4309cb397717cea7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4309cb397717cea7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4309cb397717cea7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4309cb397717cea7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4309cb397717cea7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4309cb397717cea7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4309cb397717cea7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4309cb397717cea7)]
    fn rust_4309cb397717cea7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4309cb397717cea7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4309cb397717cea7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4309CB397717CEA7,
        GROUP_NAME,
        "count_rust_linux_gnu_4309cb397717cea7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4309cb397717cea7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4309cb397717cea7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4309cb397717cea7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4309cb397717cea7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4309cb397717cea7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4309cb397717cea7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4309cb397717cea7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4309cb397717cea7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4309cb397717cea7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4309cb397717cea7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4309cb397717cea7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4309cb397717cea7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4309cb397717cea7)]
    fn reference_4309cb397717cea7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4309cb397717cea7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43dd74e5308f5b83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43DD74E5308F5B83,
        GROUP_NAME,
        "count_rust_swrite_43dd74e5308f5b83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43dd74e5308f5b83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43dd74e5308f5b83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43dd74e5308f5b83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43dd74e5308f5b83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43dd74e5308f5b83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43dd74e5308f5b83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43dd74e5308f5b83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43dd74e5308f5b83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43dd74e5308f5b83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43dd74e5308f5b83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43dd74e5308f5b83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43dd74e5308f5b83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43dd74e5308f5b83)]
    fn rust_43dd74e5308f5b83(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43dd74e5308f5b83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43dd74e5308f5b83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43DD74E5308F5B83,
        GROUP_NAME,
        "count_rust_swrite_43dd74e5308f5b83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43dd74e5308f5b83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43dd74e5308f5b83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43dd74e5308f5b83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43dd74e5308f5b83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43dd74e5308f5b83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43dd74e5308f5b83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43dd74e5308f5b83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43dd74e5308f5b83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43dd74e5308f5b83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43dd74e5308f5b83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43dd74e5308f5b83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43dd74e5308f5b83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43dd74e5308f5b83)]
    fn reference_43dd74e5308f5b83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43dd74e5308f5b83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ec1d6550442b35d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4EC1D6550442B35D,
        GROUP_NAME,
        "count_rust_series40_4ec1d6550442b35d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ec1d6550442b35d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ec1d6550442b35d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ec1d6550442b35d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ec1d6550442b35d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ec1d6550442b35d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ec1d6550442b35d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ec1d6550442b35d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ec1d6550442b35d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ec1d6550442b35d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ec1d6550442b35d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ec1d6550442b35d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ec1d6550442b35d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ec1d6550442b35d)]
    fn rust_4ec1d6550442b35d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ec1d6550442b35d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ec1d6550442b35d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4EC1D6550442B35D,
        GROUP_NAME,
        "count_rust_series40_4ec1d6550442b35d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ec1d6550442b35d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ec1d6550442b35d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ec1d6550442b35d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ec1d6550442b35d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ec1d6550442b35d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ec1d6550442b35d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ec1d6550442b35d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ec1d6550442b35d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ec1d6550442b35d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ec1d6550442b35d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ec1d6550442b35d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ec1d6550442b35d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ec1d6550442b35d)]
    fn reference_4ec1d6550442b35d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ec1d6550442b35d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fd08f1aed298e5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4FD08F1AED298E5B, GROUP_NAME, "count_rust_sunos_4fd08f1aed298e5b")]
    #[bench::empty(args = (0usize), setup = setup_rust_4fd08f1aed298e5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fd08f1aed298e5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fd08f1aed298e5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fd08f1aed298e5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fd08f1aed298e5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fd08f1aed298e5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fd08f1aed298e5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fd08f1aed298e5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fd08f1aed298e5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fd08f1aed298e5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fd08f1aed298e5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fd08f1aed298e5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fd08f1aed298e5b)]
    fn rust_4fd08f1aed298e5b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fd08f1aed298e5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fd08f1aed298e5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FD08F1AED298E5B,
        GROUP_NAME,
        "count_rust_sunos_4fd08f1aed298e5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fd08f1aed298e5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fd08f1aed298e5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fd08f1aed298e5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fd08f1aed298e5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fd08f1aed298e5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fd08f1aed298e5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fd08f1aed298e5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fd08f1aed298e5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fd08f1aed298e5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fd08f1aed298e5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fd08f1aed298e5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fd08f1aed298e5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fd08f1aed298e5b)]
    fn reference_4fd08f1aed298e5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fd08f1aed298e5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_505ca9fd832c0c8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_505CA9FD832C0C8F,
        GROUP_NAME,
        "count_rust_javascript_505ca9fd832c0c8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_505ca9fd832c0c8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_505ca9fd832c0c8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_505ca9fd832c0c8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_505ca9fd832c0c8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_505ca9fd832c0c8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_505ca9fd832c0c8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_505ca9fd832c0c8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_505ca9fd832c0c8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_505ca9fd832c0c8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_505ca9fd832c0c8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_505ca9fd832c0c8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_505ca9fd832c0c8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_505ca9fd832c0c8f)]
    fn rust_505ca9fd832c0c8f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_505ca9fd832c0c8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_505ca9fd832c0c8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_505CA9FD832C0C8F,
        GROUP_NAME,
        "count_rust_javascript_505ca9fd832c0c8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_505ca9fd832c0c8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_505ca9fd832c0c8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_505ca9fd832c0c8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_505ca9fd832c0c8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_505ca9fd832c0c8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_505ca9fd832c0c8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_505ca9fd832c0c8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_505ca9fd832c0c8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_505ca9fd832c0c8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_505ca9fd832c0c8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_505ca9fd832c0c8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_505ca9fd832c0c8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_505ca9fd832c0c8f)]
    fn reference_505ca9fd832c0c8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_505ca9fd832c0c8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53bb053d95d5d744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53BB053D95D5D744,
        GROUP_NAME,
        "count_rust_via_ggpht_com_googleimagepro_53bb053d95d5d744"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53bb053d95d5d744)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53bb053d95d5d744)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53bb053d95d5d744)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53bb053d95d5d744)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53bb053d95d5d744)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53bb053d95d5d744)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53bb053d95d5d744)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53bb053d95d5d744)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53bb053d95d5d744)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53bb053d95d5d744)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53bb053d95d5d744)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53bb053d95d5d744)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53bb053d95d5d744)]
    fn rust_53bb053d95d5d744(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53bb053d95d5d744"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53bb053d95d5d744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53BB053D95D5D744,
        GROUP_NAME,
        "count_rust_via_ggpht_com_googleimagepro_53bb053d95d5d744"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53bb053d95d5d744)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53bb053d95d5d744)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53bb053d95d5d744)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53bb053d95d5d744)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53bb053d95d5d744)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53bb053d95d5d744)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53bb053d95d5d744)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53bb053d95d5d744)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53bb053d95d5d744)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53bb053d95d5d744)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53bb053d95d5d744)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53bb053d95d5d744)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53bb053d95d5d744)]
    fn reference_53bb053d95d5d744(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53bb053d95d5d744"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57ebbce2de789f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57EBBCE2DE789F80,
        GROUP_NAME,
        "count_rust_iphone_57ebbce2de789f80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57ebbce2de789f80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57ebbce2de789f80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57ebbce2de789f80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57ebbce2de789f80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57ebbce2de789f80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57ebbce2de789f80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57ebbce2de789f80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57ebbce2de789f80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57ebbce2de789f80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57ebbce2de789f80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57ebbce2de789f80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57ebbce2de789f80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57ebbce2de789f80)]
    fn rust_57ebbce2de789f80(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57ebbce2de789f80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57ebbce2de789f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57EBBCE2DE789F80,
        GROUP_NAME,
        "count_rust_iphone_57ebbce2de789f80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57ebbce2de789f80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57ebbce2de789f80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57ebbce2de789f80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57ebbce2de789f80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57ebbce2de789f80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57ebbce2de789f80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57ebbce2de789f80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57ebbce2de789f80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57ebbce2de789f80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57ebbce2de789f80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57ebbce2de789f80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57ebbce2de789f80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57ebbce2de789f80)]
    fn reference_57ebbce2de789f80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57ebbce2de789f80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cad04a9f1a5d05d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5CAD04A9F1A5D05D, GROUP_NAME, "count_rust_linux_5cad04a9f1a5d05d")]
    #[bench::empty(args = (0usize), setup = setup_rust_5cad04a9f1a5d05d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cad04a9f1a5d05d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cad04a9f1a5d05d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cad04a9f1a5d05d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cad04a9f1a5d05d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cad04a9f1a5d05d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cad04a9f1a5d05d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cad04a9f1a5d05d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cad04a9f1a5d05d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cad04a9f1a5d05d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cad04a9f1a5d05d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cad04a9f1a5d05d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cad04a9f1a5d05d)]
    fn rust_5cad04a9f1a5d05d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cad04a9f1a5d05d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cad04a9f1a5d05d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CAD04A9F1A5D05D,
        GROUP_NAME,
        "count_rust_linux_5cad04a9f1a5d05d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cad04a9f1a5d05d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cad04a9f1a5d05d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cad04a9f1a5d05d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cad04a9f1a5d05d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cad04a9f1a5d05d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cad04a9f1a5d05d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cad04a9f1a5d05d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cad04a9f1a5d05d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cad04a9f1a5d05d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cad04a9f1a5d05d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cad04a9f1a5d05d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cad04a9f1a5d05d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cad04a9f1a5d05d)]
    fn reference_5cad04a9f1a5d05d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cad04a9f1a5d05d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60d34eee38a3dae9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60D34EEE38A3DAE9,
        GROUP_NAME,
        "count_rust_producer_scribus_pdf_library_60d34eee38a3dae9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60d34eee38a3dae9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60d34eee38a3dae9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60d34eee38a3dae9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60d34eee38a3dae9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60d34eee38a3dae9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60d34eee38a3dae9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60d34eee38a3dae9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60d34eee38a3dae9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60d34eee38a3dae9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60d34eee38a3dae9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60d34eee38a3dae9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60d34eee38a3dae9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60d34eee38a3dae9)]
    fn rust_60d34eee38a3dae9(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60d34eee38a3dae9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60d34eee38a3dae9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60D34EEE38A3DAE9,
        GROUP_NAME,
        "count_rust_producer_scribus_pdf_library_60d34eee38a3dae9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60d34eee38a3dae9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60d34eee38a3dae9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60d34eee38a3dae9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60d34eee38a3dae9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60d34eee38a3dae9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60d34eee38a3dae9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60d34eee38a3dae9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60d34eee38a3dae9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60d34eee38a3dae9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60d34eee38a3dae9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60d34eee38a3dae9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60d34eee38a3dae9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60d34eee38a3dae9)]
    fn reference_60d34eee38a3dae9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60d34eee38a3dae9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6578a8307b5e1476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6578A8307B5E1476,
        GROUP_NAME,
        "count_rust_driverw_6578a8307b5e1476"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6578a8307b5e1476)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6578a8307b5e1476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6578a8307b5e1476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6578a8307b5e1476)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6578a8307b5e1476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6578a8307b5e1476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6578a8307b5e1476)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6578a8307b5e1476)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6578a8307b5e1476)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6578a8307b5e1476)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6578a8307b5e1476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6578a8307b5e1476)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6578a8307b5e1476)]
    fn rust_6578a8307b5e1476(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6578a8307b5e1476"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6578a8307b5e1476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6578A8307B5E1476,
        GROUP_NAME,
        "count_rust_driverw_6578a8307b5e1476"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6578a8307b5e1476)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6578a8307b5e1476)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6578a8307b5e1476)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6578a8307b5e1476)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6578a8307b5e1476)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6578a8307b5e1476)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6578a8307b5e1476)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6578a8307b5e1476)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6578a8307b5e1476)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6578a8307b5e1476)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6578a8307b5e1476)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6578a8307b5e1476)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6578a8307b5e1476)]
    fn reference_6578a8307b5e1476(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6578a8307b5e1476"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6734a52953c062bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6734A52953C062BB,
        GROUP_NAME,
        "count_rust_compatible_monitis_6734a52953c062bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6734a52953c062bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6734a52953c062bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6734a52953c062bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6734a52953c062bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6734a52953c062bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6734a52953c062bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6734a52953c062bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6734a52953c062bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6734a52953c062bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6734a52953c062bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6734a52953c062bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6734a52953c062bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6734a52953c062bb)]
    fn rust_6734a52953c062bb(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6734a52953c062bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6734a52953c062bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6734A52953C062BB,
        GROUP_NAME,
        "count_rust_compatible_monitis_6734a52953c062bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6734a52953c062bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6734a52953c062bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6734a52953c062bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6734a52953c062bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6734a52953c062bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6734a52953c062bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6734a52953c062bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6734a52953c062bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6734a52953c062bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6734a52953c062bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6734a52953c062bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6734a52953c062bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6734a52953c062bb)]
    fn reference_6734a52953c062bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6734a52953c062bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68a6cf6d8165640c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68A6CF6D8165640C,
        GROUP_NAME,
        "count_rust_thor_build_68a6cf6d8165640c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68a6cf6d8165640c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68a6cf6d8165640c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68a6cf6d8165640c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68a6cf6d8165640c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68a6cf6d8165640c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68a6cf6d8165640c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68a6cf6d8165640c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68a6cf6d8165640c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68a6cf6d8165640c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68a6cf6d8165640c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68a6cf6d8165640c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68a6cf6d8165640c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68a6cf6d8165640c)]
    fn rust_68a6cf6d8165640c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68a6cf6d8165640c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68a6cf6d8165640c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68A6CF6D8165640C,
        GROUP_NAME,
        "count_rust_thor_build_68a6cf6d8165640c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68a6cf6d8165640c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68a6cf6d8165640c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68a6cf6d8165640c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68a6cf6d8165640c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68a6cf6d8165640c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68a6cf6d8165640c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68a6cf6d8165640c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68a6cf6d8165640c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68a6cf6d8165640c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68a6cf6d8165640c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68a6cf6d8165640c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68a6cf6d8165640c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68a6cf6d8165640c)]
    fn reference_68a6cf6d8165640c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68a6cf6d8165640c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_698426baf77b0712(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_698426BAF77B0712,
        GROUP_NAME,
        "count_rust_mac_os_698426baf77b0712"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_698426baf77b0712)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_698426baf77b0712)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_698426baf77b0712)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_698426baf77b0712)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_698426baf77b0712)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_698426baf77b0712)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_698426baf77b0712)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_698426baf77b0712)]
    #[bench::space_run(args = (8usize), setup = setup_rust_698426baf77b0712)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_698426baf77b0712)]
    #[bench::alternating(args = (10usize), setup = setup_rust_698426baf77b0712)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_698426baf77b0712)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_698426baf77b0712)]
    fn rust_698426baf77b0712(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_698426baf77b0712"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_698426baf77b0712(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_698426BAF77B0712,
        GROUP_NAME,
        "count_rust_mac_os_698426baf77b0712"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_698426baf77b0712)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_698426baf77b0712)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_698426baf77b0712)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_698426baf77b0712)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_698426baf77b0712)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_698426baf77b0712)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_698426baf77b0712)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_698426baf77b0712)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_698426baf77b0712)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_698426baf77b0712)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_698426baf77b0712)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_698426baf77b0712)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_698426baf77b0712)]
    fn reference_698426baf77b0712(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_698426baf77b0712"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a38b2a4c7d5fbf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6A38B2A4C7D5FBF1, GROUP_NAME, "count_rust_dll_6a38b2a4c7d5fbf1")]
    #[bench::empty(args = (0usize), setup = setup_rust_6a38b2a4c7d5fbf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a38b2a4c7d5fbf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a38b2a4c7d5fbf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a38b2a4c7d5fbf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a38b2a4c7d5fbf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a38b2a4c7d5fbf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a38b2a4c7d5fbf1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a38b2a4c7d5fbf1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a38b2a4c7d5fbf1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a38b2a4c7d5fbf1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a38b2a4c7d5fbf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a38b2a4c7d5fbf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a38b2a4c7d5fbf1)]
    fn rust_6a38b2a4c7d5fbf1(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a38b2a4c7d5fbf1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a38b2a4c7d5fbf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A38B2A4C7D5FBF1,
        GROUP_NAME,
        "count_rust_dll_6a38b2a4c7d5fbf1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a38b2a4c7d5fbf1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a38b2a4c7d5fbf1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a38b2a4c7d5fbf1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a38b2a4c7d5fbf1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a38b2a4c7d5fbf1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a38b2a4c7d5fbf1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a38b2a4c7d5fbf1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a38b2a4c7d5fbf1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a38b2a4c7d5fbf1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a38b2a4c7d5fbf1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a38b2a4c7d5fbf1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a38b2a4c7d5fbf1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a38b2a4c7d5fbf1)]
    fn reference_6a38b2a4c7d5fbf1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a38b2a4c7d5fbf1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6badc6ed94588138(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BADC6ED94588138,
        GROUP_NAME,
        "count_rust_playstation_3_6badc6ed94588138"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6badc6ed94588138)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6badc6ed94588138)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6badc6ed94588138)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6badc6ed94588138)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6badc6ed94588138)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6badc6ed94588138)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6badc6ed94588138)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6badc6ed94588138)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6badc6ed94588138)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6badc6ed94588138)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6badc6ed94588138)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6badc6ed94588138)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6badc6ed94588138)]
    fn rust_6badc6ed94588138(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6badc6ed94588138"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6badc6ed94588138(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BADC6ED94588138,
        GROUP_NAME,
        "count_rust_playstation_3_6badc6ed94588138"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6badc6ed94588138)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6badc6ed94588138)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6badc6ed94588138)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6badc6ed94588138)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6badc6ed94588138)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6badc6ed94588138)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6badc6ed94588138)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6badc6ed94588138)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6badc6ed94588138)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6badc6ed94588138)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6badc6ed94588138)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6badc6ed94588138)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6badc6ed94588138)]
    fn reference_6badc6ed94588138(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6badc6ed94588138"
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
                criterion::BenchmarkId::new(RUST_030DE963DD0B34AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_030de963dd0b34ae(regime);
                    bencher.iter(|| rust_030de963dd0b34ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_030DE963DD0B34AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_030de963dd0b34ae(regime);
                    bencher.iter(|| reference_030de963dd0b34ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B539B3771E42BF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b539b3771e42bf6(regime);
                    bencher.iter(|| rust_0b539b3771e42bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B539B3771E42BF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b539b3771e42bf6(regime);
                    bencher.iter(|| reference_0b539b3771e42bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CE48C23D037122D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ce48c23d037122d(regime);
                    bencher.iter(|| rust_0ce48c23d037122d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CE48C23D037122D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ce48c23d037122d(regime);
                    bencher.iter(|| reference_0ce48c23d037122d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_121CE03257E2057D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_121ce03257e2057d(regime);
                    bencher.iter(|| rust_121ce03257e2057d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_121CE03257E2057D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_121ce03257e2057d(regime);
                    bencher.iter(|| reference_121ce03257e2057d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1350B898389B90D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1350b898389b90d8(regime);
                    bencher.iter(|| rust_1350b898389b90d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1350B898389B90D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1350b898389b90d8(regime);
                    bencher.iter(|| reference_1350b898389b90d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17B5D76ED753BAB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17b5d76ed753bab1(regime);
                    bencher.iter(|| rust_17b5d76ed753bab1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17B5D76ED753BAB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17b5d76ed753bab1(regime);
                    bencher.iter(|| reference_17b5d76ed753bab1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_195500645D19099C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_195500645d19099c(regime);
                    bencher.iter(|| rust_195500645d19099c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_195500645D19099C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_195500645d19099c(regime);
                    bencher.iter(|| reference_195500645d19099c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A5148634A39E2AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a5148634a39e2ae(regime);
                    bencher.iter(|| rust_1a5148634a39e2ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A5148634A39E2AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a5148634a39e2ae(regime);
                    bencher.iter(|| reference_1a5148634a39e2ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B92F741598D9D89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b92f741598d9d89(regime);
                    bencher.iter(|| rust_1b92f741598d9d89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B92F741598D9D89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b92f741598d9d89(regime);
                    bencher.iter(|| reference_1b92f741598d9d89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C79CFA0DE265FB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c79cfa0de265fb2(regime);
                    bencher.iter(|| rust_1c79cfa0de265fb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C79CFA0DE265FB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c79cfa0de265fb2(regime);
                    bencher.iter(|| reference_1c79cfa0de265fb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29EB4EDDF03AEB67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29eb4eddf03aeb67(regime);
                    bencher.iter(|| rust_29eb4eddf03aeb67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29EB4EDDF03AEB67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29eb4eddf03aeb67(regime);
                    bencher.iter(|| reference_29eb4eddf03aeb67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D1F0293FAFB111E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d1f0293fafb111e(regime);
                    bencher.iter(|| rust_2d1f0293fafb111e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D1F0293FAFB111E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d1f0293fafb111e(regime);
                    bencher.iter(|| reference_2d1f0293fafb111e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3298EF082A929D23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3298ef082a929d23(regime);
                    bencher.iter(|| rust_3298ef082a929d23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3298EF082A929D23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3298ef082a929d23(regime);
                    bencher.iter(|| reference_3298ef082a929d23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35A085B3CFB54D9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35a085b3cfb54d9c(regime);
                    bencher.iter(|| rust_35a085b3cfb54d9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35A085B3CFB54D9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35a085b3cfb54d9c(regime);
                    bencher.iter(|| reference_35a085b3cfb54d9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3BD822B09A0A4D4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3bd822b09a0a4d4a(regime);
                    bencher.iter(|| rust_3bd822b09a0a4d4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3BD822B09A0A4D4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3bd822b09a0a4d4a(regime);
                    bencher.iter(|| reference_3bd822b09a0a4d4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F80CD7A63167C9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f80cd7a63167c9e(regime);
                    bencher.iter(|| rust_3f80cd7a63167c9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F80CD7A63167C9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f80cd7a63167c9e(regime);
                    bencher.iter(|| reference_3f80cd7a63167c9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_407C5C3888D87414.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_407c5c3888d87414(regime);
                    bencher.iter(|| rust_407c5c3888d87414(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_407C5C3888D87414.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_407c5c3888d87414(regime);
                    bencher.iter(|| reference_407c5c3888d87414(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4309CB397717CEA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4309cb397717cea7(regime);
                    bencher.iter(|| rust_4309cb397717cea7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4309CB397717CEA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4309cb397717cea7(regime);
                    bencher.iter(|| reference_4309cb397717cea7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43DD74E5308F5B83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43dd74e5308f5b83(regime);
                    bencher.iter(|| rust_43dd74e5308f5b83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43DD74E5308F5B83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43dd74e5308f5b83(regime);
                    bencher.iter(|| reference_43dd74e5308f5b83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4EC1D6550442B35D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ec1d6550442b35d(regime);
                    bencher.iter(|| rust_4ec1d6550442b35d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4EC1D6550442B35D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ec1d6550442b35d(regime);
                    bencher.iter(|| reference_4ec1d6550442b35d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FD08F1AED298E5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fd08f1aed298e5b(regime);
                    bencher.iter(|| rust_4fd08f1aed298e5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FD08F1AED298E5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fd08f1aed298e5b(regime);
                    bencher.iter(|| reference_4fd08f1aed298e5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_505CA9FD832C0C8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_505ca9fd832c0c8f(regime);
                    bencher.iter(|| rust_505ca9fd832c0c8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_505CA9FD832C0C8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_505ca9fd832c0c8f(regime);
                    bencher.iter(|| reference_505ca9fd832c0c8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53BB053D95D5D744.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53bb053d95d5d744(regime);
                    bencher.iter(|| rust_53bb053d95d5d744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53BB053D95D5D744.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53bb053d95d5d744(regime);
                    bencher.iter(|| reference_53bb053d95d5d744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57EBBCE2DE789F80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57ebbce2de789f80(regime);
                    bencher.iter(|| rust_57ebbce2de789f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57EBBCE2DE789F80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57ebbce2de789f80(regime);
                    bencher.iter(|| reference_57ebbce2de789f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CAD04A9F1A5D05D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cad04a9f1a5d05d(regime);
                    bencher.iter(|| rust_5cad04a9f1a5d05d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CAD04A9F1A5D05D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cad04a9f1a5d05d(regime);
                    bencher.iter(|| reference_5cad04a9f1a5d05d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60D34EEE38A3DAE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60d34eee38a3dae9(regime);
                    bencher.iter(|| rust_60d34eee38a3dae9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60D34EEE38A3DAE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60d34eee38a3dae9(regime);
                    bencher.iter(|| reference_60d34eee38a3dae9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6578A8307B5E1476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6578a8307b5e1476(regime);
                    bencher.iter(|| rust_6578a8307b5e1476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6578A8307B5E1476.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6578a8307b5e1476(regime);
                    bencher.iter(|| reference_6578a8307b5e1476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6734A52953C062BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6734a52953c062bb(regime);
                    bencher.iter(|| rust_6734a52953c062bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6734A52953C062BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6734a52953c062bb(regime);
                    bencher.iter(|| reference_6734a52953c062bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68A6CF6D8165640C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68a6cf6d8165640c(regime);
                    bencher.iter(|| rust_68a6cf6d8165640c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68A6CF6D8165640C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68a6cf6d8165640c(regime);
                    bencher.iter(|| reference_68a6cf6d8165640c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_698426BAF77B0712.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_698426baf77b0712(regime);
                    bencher.iter(|| rust_698426baf77b0712(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_698426BAF77B0712.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_698426baf77b0712(regime);
                    bencher.iter(|| reference_698426baf77b0712(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A38B2A4C7D5FBF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a38b2a4c7d5fbf1(regime);
                    bencher.iter(|| rust_6a38b2a4c7d5fbf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A38B2A4C7D5FBF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a38b2a4c7d5fbf1(regime);
                    bencher.iter(|| reference_6a38b2a4c7d5fbf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BADC6ED94588138.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6badc6ed94588138(regime);
                    bencher.iter(|| rust_6badc6ed94588138(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BADC6ED94588138.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6badc6ed94588138(regime);
                    bencher.iter(|| reference_6badc6ed94588138(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_030DE963DD0B34AE , REFERENCE_030DE963DD0B34AE , RUST_0B539B3771E42BF6 , REFERENCE_0B539B3771E42BF6 , RUST_0CE48C23D037122D , REFERENCE_0CE48C23D037122D , RUST_121CE03257E2057D , REFERENCE_121CE03257E2057D , RUST_1350B898389B90D8 , REFERENCE_1350B898389B90D8 , RUST_17B5D76ED753BAB1 , REFERENCE_17B5D76ED753BAB1 , RUST_195500645D19099C , REFERENCE_195500645D19099C , RUST_1A5148634A39E2AE , REFERENCE_1A5148634A39E2AE , RUST_1B92F741598D9D89 , REFERENCE_1B92F741598D9D89 , RUST_1C79CFA0DE265FB2 , REFERENCE_1C79CFA0DE265FB2 , RUST_29EB4EDDF03AEB67 , REFERENCE_29EB4EDDF03AEB67 , RUST_2D1F0293FAFB111E , REFERENCE_2D1F0293FAFB111E , RUST_3298EF082A929D23 , REFERENCE_3298EF082A929D23 , RUST_35A085B3CFB54D9C , REFERENCE_35A085B3CFB54D9C , RUST_3BD822B09A0A4D4A , REFERENCE_3BD822B09A0A4D4A , RUST_3F80CD7A63167C9E , REFERENCE_3F80CD7A63167C9E , RUST_407C5C3888D87414 , REFERENCE_407C5C3888D87414 , RUST_4309CB397717CEA7 , REFERENCE_4309CB397717CEA7 , RUST_43DD74E5308F5B83 , REFERENCE_43DD74E5308F5B83 , RUST_4EC1D6550442B35D , REFERENCE_4EC1D6550442B35D , RUST_4FD08F1AED298E5B , REFERENCE_4FD08F1AED298E5B , RUST_505CA9FD832C0C8F , REFERENCE_505CA9FD832C0C8F , RUST_53BB053D95D5D744 , REFERENCE_53BB053D95D5D744 , RUST_57EBBCE2DE789F80 , REFERENCE_57EBBCE2DE789F80 , RUST_5CAD04A9F1A5D05D , REFERENCE_5CAD04A9F1A5D05D , RUST_60D34EEE38A3DAE9 , REFERENCE_60D34EEE38A3DAE9 , RUST_6578A8307B5E1476 , REFERENCE_6578A8307B5E1476 , RUST_6734A52953C062BB , REFERENCE_6734A52953C062BB , RUST_68A6CF6D8165640C , REFERENCE_68A6CF6D8165640C , RUST_698426BAF77B0712 , REFERENCE_698426BAF77B0712 , RUST_6A38B2A4C7D5FBF1 , REFERENCE_6A38B2A4C7D5FBF1 , RUST_6BADC6ED94588138 , REFERENCE_6BADC6ED94588138] , } , } ,);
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
