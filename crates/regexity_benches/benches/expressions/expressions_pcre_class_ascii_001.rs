//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_class_ascii_001";
regexity::regex!(Native0, "%PDF-1\\.(3|4|6)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "%PDF-1\\.(3|4|6)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\.([a-zA-Z])", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\.([a-zA-Z])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\\\([\\/\"%;\\t\\\\])", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\\\([\\/\"%;\\t\\\\])", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "Global\\\\(s|v)_ev", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "Global\\\\(s|v)_ev", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "Main(\\$)Q[0-9][0-9][0-9][0-9]", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "Main(\\$)Q[0-9][0-9][0-9][0-9]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "; ARM; Trident/6\\.0; Touch[\\);]", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "; ARM; Trident/6\\.0; Touch[\\);]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "%PDF-1\\.[4-9]", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "%PDF-1\\.[4-9]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\n:: [A-Z]", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\n:: [A-Z]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "%PDF-1\\.[3-9]", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "%PDF-1\\.[3-9]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "URL=file:\\/\\/[a-z0-9]", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "URL=file:\\/\\/[a-z0-9]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "%PDF-1\\.[2-9]", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "%PDF-1\\.[2-9]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "strrev\\(['\"]", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "strrev\\(['\"]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "Symbian [Oo][Ss]", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "Symbian [Oo][Ss]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "GET \\/_layouts\\/1[0-9]\\/spinstall",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "GET \\/_layouts\\/1[0-9]\\/spinstall",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "ob_start\\(['\\\"]ob_gzhandler", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "ob_start\\(['\\\"]ob_gzhandler", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\/_layouts\\/1[0-9]\\/spinstall", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\/_layouts\\/1[0-9]\\/spinstall", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, ", qr/[\"\\$]/, ", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, ", qr/[\"\\$]/, ", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\+[A-Za-z]{1}\\.\\$\\$\\$ _ \\+", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\+[A-Za-z]{1}\\.\\$\\$\\$ _ \\+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\/_layouts\\/1[0-9]\\/ghostfile", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\/_layouts\\/1[0-9]\\/ghostfile", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "Black[Bb]erry;", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "Black[Bb]erry;", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "POST \\/_layouts\\/1[0-9]\\/ToolPane\\.aspx",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "POST \\/_layouts\\/1[0-9]\\/ToolPane\\.aspx",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "language=[\\\"']java[\\\"\\']", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "language=[\\\"']java[\\\"\\']", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\+[A-Za-z]{1}\\. _ _ \\$\\+[A-Za-z]{1}\\. _ \\$ _ \\+",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\+[A-Za-z]{1}\\. _ _ \\$\\+[A-Za-z]{1}\\. _ \\$ _ \\+",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[:?*<>\"'\\/\\\\]", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[:?*<>\"'\\/\\\\]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[*?[:alnum:] \\\\]", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[*?[:alnum:] \\\\]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[\\(\\)\\.\\/\\=\\,]", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[\\(\\)\\.\\/\\=\\,]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[@#$%^&_+~*=-]", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[@#$%^&_+~*=-]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[\\\\`*_{}\\[\\]()#+\\-.!~]", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[\\\\`*_{}\\[\\]()#+\\-.!~]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(?x)[0-9A-Za-z_]", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(?x)[0-9A-Za-z_]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[\\x00-\\x20\\x7F\\/\\?#@\\\\,]", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[\\x00-\\x20\\x7F\\/\\?#@\\\\,]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[<>:\"/\\\\|?*]", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[<>:\"/\\\\|?*]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[ ~\\^:\\\\\\*\\?\\[]", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[ ~\\^:\\\\\\*\\?\\[]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 387usize,
        id: "b0b36dd79622bf78",
        pattern: "%PDF-1\\.(3|4|6)",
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
        index: 6627usize,
        id: "b42a06c3a7590684",
        pattern: "\\.([a-zA-Z])",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/railties/lib/rails/generators/app_base.rb",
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
        index: 7483usize,
        id: "cd8881494a43e32f",
        pattern: "\\\\([\\/\"%;\\t\\\\])",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/ace.pm",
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
        index: 4865usize,
        id: "b6abb7d49cd7a462",
        pattern: "Global\\\\(s|v)_ev",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/MALW_KINS.yar",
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
        index: 4964usize,
        id: "fb00fde3c694d3fe",
        pattern: "Main(\\$)Q[0-9][0-9][0-9][0-9]",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/MALW_adwind_RAT.yar",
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
        index: 3766usize,
        id: "0030f0a7f4c68cb6",
        pattern: "; ARM; Trident/6\\.0; Touch[\\);]",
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
        index: 390usize,
        id: "0dd9c59c987aa2f6",
        pattern: "%PDF-1\\.[4-9]",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 8071usize,
        id: "31c3e5d71d46740d",
        pattern: "\\n:: [A-Z]",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 389usize,
        id: "4face5a3976a05e9",
        pattern: "%PDF-1\\.[3-9]",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 5205usize,
        id: "69f53c72273ab7e1",
        pattern: "URL=file:\\/\\/[a-z0-9]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_url_persitence.yar",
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
        index: 388usize,
        id: "de5ae5abe3d4ae90",
        pattern: "%PDF-1\\.[2-9]",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 13776usize,
        id: "ed04e36a6ee0e5a2",
        pattern: "strrev\\(['\"]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 5180usize,
        id: "2b690f9ae54606f6",
        pattern: "Symbian [Oo][Ss]",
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
        index: 4854usize,
        id: "148b0dbd21ba6be5",
        pattern: "GET \\/_layouts\\/1[0-9]\\/spinstall",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_sharepoint_jul25.yar",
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
        index: 13593usize,
        id: "1e6b2e80648795d7",
        pattern: "ob_start\\(['\\\"]ob_gzhandler",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6880usize,
        id: "28ebbba04b560d55",
        pattern: "\\/_layouts\\/1[0-9]\\/spinstall",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_sharepoint_jul25.yar",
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
        index: 3266usize,
        id: "2a322ffb7bfd861e",
        pattern: ", qr/[\"\\$]/, ",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/local/lib.pm",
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
        index: 6576usize,
        id: "342200e18beaf6a5",
        pattern: "\\+[A-Za-z]{1}\\.\\$\\$\\$ _ \\+",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_Waterbug.yar",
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
        index: 6879usize,
        id: "900910e2be4473ae",
        pattern: "\\/_layouts\\/1[0-9]\\/ghostfile",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_sharepoint_jul25.yar",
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
        index: 4666usize,
        id: "cdb62021fdaaf9db",
        pattern: "Black[Bb]erry;",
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
        index: 5061usize,
        id: "f618e798089c3f67",
        pattern: "POST \\/_layouts\\/1[0-9]\\/ToolPane\\.aspx",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_sharepoint_jul25.yar",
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
        index: 13504usize,
        id: "60ef324ad0d5f4e0",
        pattern: "language=[\\\"']java[\\\"\\']",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6575usize,
        id: "1bd46d018c041528",
        pattern: "\\+[A-Za-z]{1}\\. _ _ \\$\\+[A-Za-z]{1}\\. _ \\$ _ \\+",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_Waterbug.yar",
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
        index: 5531usize,
        id: "0a581b2b7bf3b054",
        pattern: "[:?*<>\"'\\/\\\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Config/ConfigBase.php",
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
        index: 5402usize,
        id: "13c137b89af832c1",
        pattern: "[*?[:alnum:] \\\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Finder/Iterator/MultiplePcreFilterIterator.php",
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
        index: 5619usize,
        id: "15e4db5f363498b0",
        pattern: "[\\(\\)\\.\\/\\=\\,]",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/pir.pm",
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
        index: 5571usize,
        id: "6aef946052d1f9c7",
        pattern: "[@#$%^&_+~*=-]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_spellchecker.php",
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
        index: 5672usize,
        id: "7aa700d4f98ed06d",
        pattern: "[\\\\`*_{}\\[\\]()#+\\-.!~]",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/plain_text_to_markdown.rb",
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
        index: 1771usize,
        id: "8513d6a028fd9e56",
        pattern: "(?x)[0-9A-Za-z_]",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/github/vscode-codeql/blob/f50e5f2756331d89a6b89e53dd28dbb3c903c4cc/syntaxes/ql.tmLanguage.json",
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
        index: 5816usize,
        id: "86118412dd5f06a2",
        pattern: "[\\x00-\\x20\\x7F\\/\\?#@\\\\,]",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Http/Factory/UriFactory.php",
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
        index: 5539usize,
        id: "8c7779d8509bbdbd",
        pattern: "[<>:\"/\\\\|?*]",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Filesystem.php",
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
        index: 5318usize,
        id: "8cab44d385b4b33d",
        pattern: "[ ~\\^:\\\\\\*\\?\\[]",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsimport.perl",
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
    fn setup_rust_b0b36dd79622bf78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0B36DD79622BF78,
        GROUP_NAME,
        "count_rust_pdf_1_3_4_b0b36dd79622bf78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0b36dd79622bf78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0b36dd79622bf78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0b36dd79622bf78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0b36dd79622bf78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0b36dd79622bf78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0b36dd79622bf78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0b36dd79622bf78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0b36dd79622bf78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0b36dd79622bf78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0b36dd79622bf78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0b36dd79622bf78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0b36dd79622bf78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0b36dd79622bf78)]
    fn rust_b0b36dd79622bf78(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0b36dd79622bf78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0b36dd79622bf78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0B36DD79622BF78,
        GROUP_NAME,
        "count_rust_pdf_1_3_4_b0b36dd79622bf78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0b36dd79622bf78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0b36dd79622bf78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0b36dd79622bf78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0b36dd79622bf78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0b36dd79622bf78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0b36dd79622bf78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0b36dd79622bf78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0b36dd79622bf78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0b36dd79622bf78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0b36dd79622bf78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0b36dd79622bf78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0b36dd79622bf78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0b36dd79622bf78)]
    fn reference_b0b36dd79622bf78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0b36dd79622bf78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b42a06c3a7590684(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B42A06C3A7590684,
        GROUP_NAME,
        "count_rust_a_za_z_b42a06c3a7590684"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b42a06c3a7590684)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b42a06c3a7590684)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b42a06c3a7590684)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b42a06c3a7590684)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b42a06c3a7590684)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b42a06c3a7590684)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b42a06c3a7590684)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b42a06c3a7590684)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b42a06c3a7590684)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b42a06c3a7590684)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b42a06c3a7590684)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b42a06c3a7590684)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b42a06c3a7590684)]
    fn rust_b42a06c3a7590684(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b42a06c3a7590684"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b42a06c3a7590684(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B42A06C3A7590684,
        GROUP_NAME,
        "count_rust_a_za_z_b42a06c3a7590684"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b42a06c3a7590684)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b42a06c3a7590684)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b42a06c3a7590684)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b42a06c3a7590684)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b42a06c3a7590684)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b42a06c3a7590684)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b42a06c3a7590684)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b42a06c3a7590684)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b42a06c3a7590684)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b42a06c3a7590684)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b42a06c3a7590684)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b42a06c3a7590684)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b42a06c3a7590684)]
    fn reference_b42a06c3a7590684(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b42a06c3a7590684"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd8881494a43e32f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CD8881494A43E32F, GROUP_NAME, "count_rust_t_cd8881494a43e32f")]
    #[bench::empty(args = (0usize), setup = setup_rust_cd8881494a43e32f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd8881494a43e32f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd8881494a43e32f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd8881494a43e32f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd8881494a43e32f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd8881494a43e32f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd8881494a43e32f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd8881494a43e32f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd8881494a43e32f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd8881494a43e32f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd8881494a43e32f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd8881494a43e32f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd8881494a43e32f)]
    fn rust_cd8881494a43e32f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd8881494a43e32f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd8881494a43e32f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD8881494A43E32F,
        GROUP_NAME,
        "count_rust_t_cd8881494a43e32f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd8881494a43e32f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd8881494a43e32f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd8881494a43e32f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd8881494a43e32f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd8881494a43e32f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd8881494a43e32f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd8881494a43e32f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd8881494a43e32f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd8881494a43e32f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd8881494a43e32f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd8881494a43e32f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd8881494a43e32f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd8881494a43e32f)]
    fn reference_cd8881494a43e32f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd8881494a43e32f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6abb7d49cd7a462(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6ABB7D49CD7A462,
        GROUP_NAME,
        "count_rust_global_s_v_ev_b6abb7d49cd7a462"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6abb7d49cd7a462)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6abb7d49cd7a462)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6abb7d49cd7a462)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6abb7d49cd7a462)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6abb7d49cd7a462)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6abb7d49cd7a462)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6abb7d49cd7a462)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6abb7d49cd7a462)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6abb7d49cd7a462)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6abb7d49cd7a462)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6abb7d49cd7a462)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6abb7d49cd7a462)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6abb7d49cd7a462)]
    fn rust_b6abb7d49cd7a462(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6abb7d49cd7a462"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6abb7d49cd7a462(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6ABB7D49CD7A462,
        GROUP_NAME,
        "count_rust_global_s_v_ev_b6abb7d49cd7a462"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6abb7d49cd7a462)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6abb7d49cd7a462)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6abb7d49cd7a462)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6abb7d49cd7a462)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6abb7d49cd7a462)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6abb7d49cd7a462)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6abb7d49cd7a462)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6abb7d49cd7a462)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6abb7d49cd7a462)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6abb7d49cd7a462)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6abb7d49cd7a462)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6abb7d49cd7a462)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6abb7d49cd7a462)]
    fn reference_b6abb7d49cd7a462(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6abb7d49cd7a462"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb00fde3c694d3fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB00FDE3C694D3FE,
        GROUP_NAME,
        "count_rust_main_q_0_9_fb00fde3c694d3fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb00fde3c694d3fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb00fde3c694d3fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb00fde3c694d3fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb00fde3c694d3fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb00fde3c694d3fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb00fde3c694d3fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb00fde3c694d3fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb00fde3c694d3fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb00fde3c694d3fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb00fde3c694d3fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb00fde3c694d3fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb00fde3c694d3fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb00fde3c694d3fe)]
    fn rust_fb00fde3c694d3fe(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb00fde3c694d3fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb00fde3c694d3fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB00FDE3C694D3FE,
        GROUP_NAME,
        "count_rust_main_q_0_9_fb00fde3c694d3fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb00fde3c694d3fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb00fde3c694d3fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb00fde3c694d3fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb00fde3c694d3fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb00fde3c694d3fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb00fde3c694d3fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb00fde3c694d3fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb00fde3c694d3fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb00fde3c694d3fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb00fde3c694d3fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb00fde3c694d3fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb00fde3c694d3fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb00fde3c694d3fe)]
    fn reference_fb00fde3c694d3fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb00fde3c694d3fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0030f0a7f4c68cb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0030F0A7F4C68CB6,
        GROUP_NAME,
        "count_rust_arm_trident_6_0_0030f0a7f4c68cb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0030f0a7f4c68cb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0030f0a7f4c68cb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0030f0a7f4c68cb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0030f0a7f4c68cb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0030f0a7f4c68cb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0030f0a7f4c68cb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0030f0a7f4c68cb6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0030f0a7f4c68cb6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0030f0a7f4c68cb6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0030f0a7f4c68cb6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0030f0a7f4c68cb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0030f0a7f4c68cb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0030f0a7f4c68cb6)]
    fn rust_0030f0a7f4c68cb6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0030f0a7f4c68cb6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0030f0a7f4c68cb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0030F0A7F4C68CB6,
        GROUP_NAME,
        "count_rust_arm_trident_6_0_0030f0a7f4c68cb6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0030f0a7f4c68cb6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0030f0a7f4c68cb6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0030f0a7f4c68cb6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0030f0a7f4c68cb6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0030f0a7f4c68cb6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0030f0a7f4c68cb6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0030f0a7f4c68cb6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0030f0a7f4c68cb6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0030f0a7f4c68cb6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0030f0a7f4c68cb6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0030f0a7f4c68cb6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0030f0a7f4c68cb6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0030f0a7f4c68cb6)]
    fn reference_0030f0a7f4c68cb6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0030f0a7f4c68cb6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0dd9c59c987aa2f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DD9C59C987AA2F6,
        GROUP_NAME,
        "count_rust_pdf_1_4_9_0dd9c59c987aa2f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0dd9c59c987aa2f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0dd9c59c987aa2f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0dd9c59c987aa2f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0dd9c59c987aa2f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0dd9c59c987aa2f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0dd9c59c987aa2f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0dd9c59c987aa2f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0dd9c59c987aa2f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0dd9c59c987aa2f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0dd9c59c987aa2f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0dd9c59c987aa2f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0dd9c59c987aa2f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0dd9c59c987aa2f6)]
    fn rust_0dd9c59c987aa2f6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0dd9c59c987aa2f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0dd9c59c987aa2f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DD9C59C987AA2F6,
        GROUP_NAME,
        "count_rust_pdf_1_4_9_0dd9c59c987aa2f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0dd9c59c987aa2f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0dd9c59c987aa2f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0dd9c59c987aa2f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0dd9c59c987aa2f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0dd9c59c987aa2f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0dd9c59c987aa2f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0dd9c59c987aa2f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0dd9c59c987aa2f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0dd9c59c987aa2f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0dd9c59c987aa2f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0dd9c59c987aa2f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0dd9c59c987aa2f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0dd9c59c987aa2f6)]
    fn reference_0dd9c59c987aa2f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0dd9c59c987aa2f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31c3e5d71d46740d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_31C3E5D71D46740D, GROUP_NAME, "count_rust_n_a_z_31c3e5d71d46740d")]
    #[bench::empty(args = (0usize), setup = setup_rust_31c3e5d71d46740d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31c3e5d71d46740d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31c3e5d71d46740d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31c3e5d71d46740d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31c3e5d71d46740d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31c3e5d71d46740d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31c3e5d71d46740d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31c3e5d71d46740d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31c3e5d71d46740d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31c3e5d71d46740d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31c3e5d71d46740d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31c3e5d71d46740d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31c3e5d71d46740d)]
    fn rust_31c3e5d71d46740d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31c3e5d71d46740d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31c3e5d71d46740d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31C3E5D71D46740D,
        GROUP_NAME,
        "count_rust_n_a_z_31c3e5d71d46740d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31c3e5d71d46740d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31c3e5d71d46740d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31c3e5d71d46740d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31c3e5d71d46740d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31c3e5d71d46740d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31c3e5d71d46740d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31c3e5d71d46740d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31c3e5d71d46740d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31c3e5d71d46740d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31c3e5d71d46740d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31c3e5d71d46740d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31c3e5d71d46740d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31c3e5d71d46740d)]
    fn reference_31c3e5d71d46740d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31c3e5d71d46740d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4face5a3976a05e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FACE5A3976A05E9,
        GROUP_NAME,
        "count_rust_pdf_1_3_9_4face5a3976a05e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4face5a3976a05e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4face5a3976a05e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4face5a3976a05e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4face5a3976a05e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4face5a3976a05e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4face5a3976a05e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4face5a3976a05e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4face5a3976a05e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4face5a3976a05e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4face5a3976a05e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4face5a3976a05e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4face5a3976a05e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4face5a3976a05e9)]
    fn rust_4face5a3976a05e9(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4face5a3976a05e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4face5a3976a05e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FACE5A3976A05E9,
        GROUP_NAME,
        "count_rust_pdf_1_3_9_4face5a3976a05e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4face5a3976a05e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4face5a3976a05e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4face5a3976a05e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4face5a3976a05e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4face5a3976a05e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4face5a3976a05e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4face5a3976a05e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4face5a3976a05e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4face5a3976a05e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4face5a3976a05e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4face5a3976a05e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4face5a3976a05e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4face5a3976a05e9)]
    fn reference_4face5a3976a05e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4face5a3976a05e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69f53c72273ab7e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69F53C72273AB7E1,
        GROUP_NAME,
        "count_rust_url_file_a_z0_69f53c72273ab7e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69f53c72273ab7e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69f53c72273ab7e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69f53c72273ab7e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69f53c72273ab7e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69f53c72273ab7e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69f53c72273ab7e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69f53c72273ab7e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69f53c72273ab7e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69f53c72273ab7e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69f53c72273ab7e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69f53c72273ab7e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69f53c72273ab7e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69f53c72273ab7e1)]
    fn rust_69f53c72273ab7e1(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69f53c72273ab7e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69f53c72273ab7e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69F53C72273AB7E1,
        GROUP_NAME,
        "count_rust_url_file_a_z0_69f53c72273ab7e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69f53c72273ab7e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69f53c72273ab7e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69f53c72273ab7e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69f53c72273ab7e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69f53c72273ab7e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69f53c72273ab7e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69f53c72273ab7e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69f53c72273ab7e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69f53c72273ab7e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69f53c72273ab7e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69f53c72273ab7e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69f53c72273ab7e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69f53c72273ab7e1)]
    fn reference_69f53c72273ab7e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69f53c72273ab7e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de5ae5abe3d4ae90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE5AE5ABE3D4AE90,
        GROUP_NAME,
        "count_rust_pdf_1_2_9_de5ae5abe3d4ae90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de5ae5abe3d4ae90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de5ae5abe3d4ae90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de5ae5abe3d4ae90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de5ae5abe3d4ae90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de5ae5abe3d4ae90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de5ae5abe3d4ae90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de5ae5abe3d4ae90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de5ae5abe3d4ae90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de5ae5abe3d4ae90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de5ae5abe3d4ae90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de5ae5abe3d4ae90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de5ae5abe3d4ae90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de5ae5abe3d4ae90)]
    fn rust_de5ae5abe3d4ae90(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de5ae5abe3d4ae90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de5ae5abe3d4ae90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE5AE5ABE3D4AE90,
        GROUP_NAME,
        "count_rust_pdf_1_2_9_de5ae5abe3d4ae90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de5ae5abe3d4ae90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de5ae5abe3d4ae90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de5ae5abe3d4ae90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de5ae5abe3d4ae90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de5ae5abe3d4ae90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de5ae5abe3d4ae90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de5ae5abe3d4ae90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de5ae5abe3d4ae90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de5ae5abe3d4ae90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de5ae5abe3d4ae90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de5ae5abe3d4ae90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de5ae5abe3d4ae90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de5ae5abe3d4ae90)]
    fn reference_de5ae5abe3d4ae90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de5ae5abe3d4ae90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed04e36a6ee0e5a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED04E36A6EE0E5A2,
        GROUP_NAME,
        "count_rust_strrev_ed04e36a6ee0e5a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed04e36a6ee0e5a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed04e36a6ee0e5a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed04e36a6ee0e5a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed04e36a6ee0e5a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed04e36a6ee0e5a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed04e36a6ee0e5a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed04e36a6ee0e5a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed04e36a6ee0e5a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed04e36a6ee0e5a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed04e36a6ee0e5a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed04e36a6ee0e5a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed04e36a6ee0e5a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed04e36a6ee0e5a2)]
    fn rust_ed04e36a6ee0e5a2(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed04e36a6ee0e5a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed04e36a6ee0e5a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED04E36A6EE0E5A2,
        GROUP_NAME,
        "count_rust_strrev_ed04e36a6ee0e5a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed04e36a6ee0e5a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed04e36a6ee0e5a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed04e36a6ee0e5a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed04e36a6ee0e5a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed04e36a6ee0e5a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed04e36a6ee0e5a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed04e36a6ee0e5a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed04e36a6ee0e5a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed04e36a6ee0e5a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed04e36a6ee0e5a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed04e36a6ee0e5a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed04e36a6ee0e5a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed04e36a6ee0e5a2)]
    fn reference_ed04e36a6ee0e5a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed04e36a6ee0e5a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b690f9ae54606f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B690F9AE54606F6,
        GROUP_NAME,
        "count_rust_symbian_oo_ss_2b690f9ae54606f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b690f9ae54606f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b690f9ae54606f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b690f9ae54606f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b690f9ae54606f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b690f9ae54606f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b690f9ae54606f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b690f9ae54606f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b690f9ae54606f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b690f9ae54606f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b690f9ae54606f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b690f9ae54606f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b690f9ae54606f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b690f9ae54606f6)]
    fn rust_2b690f9ae54606f6(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b690f9ae54606f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b690f9ae54606f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B690F9AE54606F6,
        GROUP_NAME,
        "count_rust_symbian_oo_ss_2b690f9ae54606f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b690f9ae54606f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b690f9ae54606f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b690f9ae54606f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b690f9ae54606f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b690f9ae54606f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b690f9ae54606f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b690f9ae54606f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b690f9ae54606f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b690f9ae54606f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b690f9ae54606f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b690f9ae54606f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b690f9ae54606f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b690f9ae54606f6)]
    fn reference_2b690f9ae54606f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b690f9ae54606f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_148b0dbd21ba6be5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_148B0DBD21BA6BE5,
        GROUP_NAME,
        "count_rust_get_layouts_1_0_148b0dbd21ba6be5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_148b0dbd21ba6be5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_148b0dbd21ba6be5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_148b0dbd21ba6be5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_148b0dbd21ba6be5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_148b0dbd21ba6be5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_148b0dbd21ba6be5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_148b0dbd21ba6be5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_148b0dbd21ba6be5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_148b0dbd21ba6be5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_148b0dbd21ba6be5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_148b0dbd21ba6be5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_148b0dbd21ba6be5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_148b0dbd21ba6be5)]
    fn rust_148b0dbd21ba6be5(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_148b0dbd21ba6be5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_148b0dbd21ba6be5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_148B0DBD21BA6BE5,
        GROUP_NAME,
        "count_rust_get_layouts_1_0_148b0dbd21ba6be5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_148b0dbd21ba6be5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_148b0dbd21ba6be5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_148b0dbd21ba6be5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_148b0dbd21ba6be5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_148b0dbd21ba6be5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_148b0dbd21ba6be5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_148b0dbd21ba6be5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_148b0dbd21ba6be5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_148b0dbd21ba6be5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_148b0dbd21ba6be5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_148b0dbd21ba6be5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_148b0dbd21ba6be5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_148b0dbd21ba6be5)]
    fn reference_148b0dbd21ba6be5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_148b0dbd21ba6be5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e6b2e80648795d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E6B2E80648795D7,
        GROUP_NAME,
        "count_rust_ob_start_ob_gzhandler_1e6b2e80648795d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e6b2e80648795d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e6b2e80648795d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e6b2e80648795d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e6b2e80648795d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e6b2e80648795d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e6b2e80648795d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e6b2e80648795d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e6b2e80648795d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e6b2e80648795d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e6b2e80648795d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e6b2e80648795d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e6b2e80648795d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e6b2e80648795d7)]
    fn rust_1e6b2e80648795d7(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e6b2e80648795d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e6b2e80648795d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E6B2E80648795D7,
        GROUP_NAME,
        "count_rust_ob_start_ob_gzhandler_1e6b2e80648795d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e6b2e80648795d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e6b2e80648795d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e6b2e80648795d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e6b2e80648795d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e6b2e80648795d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e6b2e80648795d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e6b2e80648795d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e6b2e80648795d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e6b2e80648795d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e6b2e80648795d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e6b2e80648795d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e6b2e80648795d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e6b2e80648795d7)]
    fn reference_1e6b2e80648795d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e6b2e80648795d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28ebbba04b560d55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28EBBBA04B560D55,
        GROUP_NAME,
        "count_rust_layouts_1_0_9_28ebbba04b560d55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28ebbba04b560d55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28ebbba04b560d55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28ebbba04b560d55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28ebbba04b560d55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28ebbba04b560d55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28ebbba04b560d55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28ebbba04b560d55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28ebbba04b560d55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28ebbba04b560d55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28ebbba04b560d55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28ebbba04b560d55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28ebbba04b560d55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28ebbba04b560d55)]
    fn rust_28ebbba04b560d55(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28ebbba04b560d55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28ebbba04b560d55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28EBBBA04B560D55,
        GROUP_NAME,
        "count_rust_layouts_1_0_9_28ebbba04b560d55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28ebbba04b560d55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28ebbba04b560d55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28ebbba04b560d55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28ebbba04b560d55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28ebbba04b560d55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28ebbba04b560d55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28ebbba04b560d55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28ebbba04b560d55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28ebbba04b560d55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28ebbba04b560d55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28ebbba04b560d55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28ebbba04b560d55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28ebbba04b560d55)]
    fn reference_28ebbba04b560d55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28ebbba04b560d55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a322ffb7bfd861e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2A322FFB7BFD861E, GROUP_NAME, "count_rust_qr_2a322ffb7bfd861e")]
    #[bench::empty(args = (0usize), setup = setup_rust_2a322ffb7bfd861e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a322ffb7bfd861e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a322ffb7bfd861e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a322ffb7bfd861e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a322ffb7bfd861e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a322ffb7bfd861e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a322ffb7bfd861e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a322ffb7bfd861e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a322ffb7bfd861e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a322ffb7bfd861e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a322ffb7bfd861e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a322ffb7bfd861e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a322ffb7bfd861e)]
    fn rust_2a322ffb7bfd861e(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a322ffb7bfd861e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a322ffb7bfd861e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A322FFB7BFD861E,
        GROUP_NAME,
        "count_rust_qr_2a322ffb7bfd861e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a322ffb7bfd861e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a322ffb7bfd861e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a322ffb7bfd861e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a322ffb7bfd861e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a322ffb7bfd861e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a322ffb7bfd861e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a322ffb7bfd861e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a322ffb7bfd861e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a322ffb7bfd861e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a322ffb7bfd861e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a322ffb7bfd861e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a322ffb7bfd861e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a322ffb7bfd861e)]
    fn reference_2a322ffb7bfd861e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a322ffb7bfd861e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_342200e18beaf6a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_342200E18BEAF6A5,
        GROUP_NAME,
        "count_rust_a_za_z_1_342200e18beaf6a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_342200e18beaf6a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_342200e18beaf6a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_342200e18beaf6a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_342200e18beaf6a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_342200e18beaf6a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_342200e18beaf6a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_342200e18beaf6a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_342200e18beaf6a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_342200e18beaf6a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_342200e18beaf6a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_342200e18beaf6a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_342200e18beaf6a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_342200e18beaf6a5)]
    fn rust_342200e18beaf6a5(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_342200e18beaf6a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_342200e18beaf6a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_342200E18BEAF6A5,
        GROUP_NAME,
        "count_rust_a_za_z_1_342200e18beaf6a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_342200e18beaf6a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_342200e18beaf6a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_342200e18beaf6a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_342200e18beaf6a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_342200e18beaf6a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_342200e18beaf6a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_342200e18beaf6a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_342200e18beaf6a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_342200e18beaf6a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_342200e18beaf6a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_342200e18beaf6a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_342200e18beaf6a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_342200e18beaf6a5)]
    fn reference_342200e18beaf6a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_342200e18beaf6a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_900910e2be4473ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_900910E2BE4473AE,
        GROUP_NAME,
        "count_rust_layouts_1_0_9_900910e2be4473ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_900910e2be4473ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_900910e2be4473ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_900910e2be4473ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_900910e2be4473ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_900910e2be4473ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_900910e2be4473ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_900910e2be4473ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_900910e2be4473ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_900910e2be4473ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_900910e2be4473ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_900910e2be4473ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_900910e2be4473ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_900910e2be4473ae)]
    fn rust_900910e2be4473ae(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_900910e2be4473ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_900910e2be4473ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_900910E2BE4473AE,
        GROUP_NAME,
        "count_rust_layouts_1_0_9_900910e2be4473ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_900910e2be4473ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_900910e2be4473ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_900910e2be4473ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_900910e2be4473ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_900910e2be4473ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_900910e2be4473ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_900910e2be4473ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_900910e2be4473ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_900910e2be4473ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_900910e2be4473ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_900910e2be4473ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_900910e2be4473ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_900910e2be4473ae)]
    fn reference_900910e2be4473ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_900910e2be4473ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdb62021fdaaf9db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDB62021FDAAF9DB,
        GROUP_NAME,
        "count_rust_black_bb_erry_cdb62021fdaaf9db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cdb62021fdaaf9db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdb62021fdaaf9db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdb62021fdaaf9db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdb62021fdaaf9db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdb62021fdaaf9db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdb62021fdaaf9db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdb62021fdaaf9db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdb62021fdaaf9db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdb62021fdaaf9db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdb62021fdaaf9db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdb62021fdaaf9db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdb62021fdaaf9db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdb62021fdaaf9db)]
    fn rust_cdb62021fdaaf9db(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdb62021fdaaf9db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdb62021fdaaf9db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDB62021FDAAF9DB,
        GROUP_NAME,
        "count_rust_black_bb_erry_cdb62021fdaaf9db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdb62021fdaaf9db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdb62021fdaaf9db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdb62021fdaaf9db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdb62021fdaaf9db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdb62021fdaaf9db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdb62021fdaaf9db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdb62021fdaaf9db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdb62021fdaaf9db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdb62021fdaaf9db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdb62021fdaaf9db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdb62021fdaaf9db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdb62021fdaaf9db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdb62021fdaaf9db)]
    fn reference_cdb62021fdaaf9db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdb62021fdaaf9db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f618e798089c3f67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F618E798089C3F67,
        GROUP_NAME,
        "count_rust_post_layouts_1_0_f618e798089c3f67"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f618e798089c3f67)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f618e798089c3f67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f618e798089c3f67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f618e798089c3f67)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f618e798089c3f67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f618e798089c3f67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f618e798089c3f67)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f618e798089c3f67)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f618e798089c3f67)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f618e798089c3f67)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f618e798089c3f67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f618e798089c3f67)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f618e798089c3f67)]
    fn rust_f618e798089c3f67(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f618e798089c3f67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f618e798089c3f67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F618E798089C3F67,
        GROUP_NAME,
        "count_rust_post_layouts_1_0_f618e798089c3f67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f618e798089c3f67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f618e798089c3f67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f618e798089c3f67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f618e798089c3f67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f618e798089c3f67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f618e798089c3f67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f618e798089c3f67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f618e798089c3f67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f618e798089c3f67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f618e798089c3f67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f618e798089c3f67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f618e798089c3f67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f618e798089c3f67)]
    fn reference_f618e798089c3f67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f618e798089c3f67"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60ef324ad0d5f4e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60EF324AD0D5F4E0,
        GROUP_NAME,
        "count_rust_language_java_60ef324ad0d5f4e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60ef324ad0d5f4e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60ef324ad0d5f4e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60ef324ad0d5f4e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60ef324ad0d5f4e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60ef324ad0d5f4e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60ef324ad0d5f4e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60ef324ad0d5f4e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60ef324ad0d5f4e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60ef324ad0d5f4e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60ef324ad0d5f4e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60ef324ad0d5f4e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60ef324ad0d5f4e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60ef324ad0d5f4e0)]
    fn rust_60ef324ad0d5f4e0(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60ef324ad0d5f4e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60ef324ad0d5f4e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60EF324AD0D5F4E0,
        GROUP_NAME,
        "count_rust_language_java_60ef324ad0d5f4e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60ef324ad0d5f4e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60ef324ad0d5f4e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60ef324ad0d5f4e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60ef324ad0d5f4e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60ef324ad0d5f4e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60ef324ad0d5f4e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60ef324ad0d5f4e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60ef324ad0d5f4e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60ef324ad0d5f4e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60ef324ad0d5f4e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60ef324ad0d5f4e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60ef324ad0d5f4e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60ef324ad0d5f4e0)]
    fn reference_60ef324ad0d5f4e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60ef324ad0d5f4e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bd46d018c041528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BD46D018C041528,
        GROUP_NAME,
        "count_rust_a_za_z_1_1bd46d018c041528"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1bd46d018c041528)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bd46d018c041528)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bd46d018c041528)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bd46d018c041528)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bd46d018c041528)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bd46d018c041528)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bd46d018c041528)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bd46d018c041528)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bd46d018c041528)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bd46d018c041528)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bd46d018c041528)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bd46d018c041528)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bd46d018c041528)]
    fn rust_1bd46d018c041528(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bd46d018c041528"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bd46d018c041528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BD46D018C041528,
        GROUP_NAME,
        "count_rust_a_za_z_1_1bd46d018c041528"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bd46d018c041528)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bd46d018c041528)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bd46d018c041528)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bd46d018c041528)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bd46d018c041528)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bd46d018c041528)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bd46d018c041528)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bd46d018c041528)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bd46d018c041528)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bd46d018c041528)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bd46d018c041528)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bd46d018c041528)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bd46d018c041528)]
    fn reference_1bd46d018c041528(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bd46d018c041528"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a581b2b7bf3b054(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A581B2B7BF3B054,
        GROUP_NAME,
        "count_rust_pattern_0a581b2b7bf3b054"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a581b2b7bf3b054)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a581b2b7bf3b054)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a581b2b7bf3b054)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a581b2b7bf3b054)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a581b2b7bf3b054)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a581b2b7bf3b054)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a581b2b7bf3b054)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a581b2b7bf3b054)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a581b2b7bf3b054)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a581b2b7bf3b054)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a581b2b7bf3b054)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a581b2b7bf3b054)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a581b2b7bf3b054)]
    fn rust_0a581b2b7bf3b054(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a581b2b7bf3b054"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a581b2b7bf3b054(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A581B2B7BF3B054,
        GROUP_NAME,
        "count_rust_pattern_0a581b2b7bf3b054"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a581b2b7bf3b054)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a581b2b7bf3b054)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a581b2b7bf3b054)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a581b2b7bf3b054)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a581b2b7bf3b054)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a581b2b7bf3b054)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a581b2b7bf3b054)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a581b2b7bf3b054)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a581b2b7bf3b054)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a581b2b7bf3b054)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a581b2b7bf3b054)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a581b2b7bf3b054)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a581b2b7bf3b054)]
    fn reference_0a581b2b7bf3b054(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a581b2b7bf3b054"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_13c137b89af832c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_13C137B89AF832C1, GROUP_NAME, "count_rust_alnum_13c137b89af832c1")]
    #[bench::empty(args = (0usize), setup = setup_rust_13c137b89af832c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13c137b89af832c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13c137b89af832c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13c137b89af832c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13c137b89af832c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13c137b89af832c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13c137b89af832c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13c137b89af832c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13c137b89af832c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13c137b89af832c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13c137b89af832c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13c137b89af832c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13c137b89af832c1)]
    fn rust_13c137b89af832c1(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13c137b89af832c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13c137b89af832c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13C137B89AF832C1,
        GROUP_NAME,
        "count_rust_alnum_13c137b89af832c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13c137b89af832c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13c137b89af832c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13c137b89af832c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13c137b89af832c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13c137b89af832c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13c137b89af832c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13c137b89af832c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13c137b89af832c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13c137b89af832c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13c137b89af832c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13c137b89af832c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13c137b89af832c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13c137b89af832c1)]
    fn reference_13c137b89af832c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13c137b89af832c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15e4db5f363498b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15E4DB5F363498B0,
        GROUP_NAME,
        "count_rust_pattern_15e4db5f363498b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15e4db5f363498b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15e4db5f363498b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15e4db5f363498b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15e4db5f363498b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15e4db5f363498b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15e4db5f363498b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15e4db5f363498b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15e4db5f363498b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15e4db5f363498b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15e4db5f363498b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15e4db5f363498b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15e4db5f363498b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15e4db5f363498b0)]
    fn rust_15e4db5f363498b0(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15e4db5f363498b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15e4db5f363498b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15E4DB5F363498B0,
        GROUP_NAME,
        "count_rust_pattern_15e4db5f363498b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15e4db5f363498b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15e4db5f363498b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15e4db5f363498b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15e4db5f363498b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15e4db5f363498b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15e4db5f363498b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15e4db5f363498b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15e4db5f363498b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15e4db5f363498b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15e4db5f363498b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15e4db5f363498b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15e4db5f363498b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15e4db5f363498b0)]
    fn reference_15e4db5f363498b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15e4db5f363498b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6aef946052d1f9c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6AEF946052D1F9C7,
        GROUP_NAME,
        "count_rust_pattern_6aef946052d1f9c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6aef946052d1f9c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6aef946052d1f9c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6aef946052d1f9c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6aef946052d1f9c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6aef946052d1f9c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6aef946052d1f9c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6aef946052d1f9c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6aef946052d1f9c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6aef946052d1f9c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6aef946052d1f9c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6aef946052d1f9c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6aef946052d1f9c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6aef946052d1f9c7)]
    fn rust_6aef946052d1f9c7(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6aef946052d1f9c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6aef946052d1f9c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6AEF946052D1F9C7,
        GROUP_NAME,
        "count_rust_pattern_6aef946052d1f9c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6aef946052d1f9c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6aef946052d1f9c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6aef946052d1f9c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6aef946052d1f9c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6aef946052d1f9c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6aef946052d1f9c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6aef946052d1f9c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6aef946052d1f9c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6aef946052d1f9c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6aef946052d1f9c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6aef946052d1f9c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6aef946052d1f9c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6aef946052d1f9c7)]
    fn reference_6aef946052d1f9c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6aef946052d1f9c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7aa700d4f98ed06d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7AA700D4F98ED06D,
        GROUP_NAME,
        "count_rust_pattern_7aa700d4f98ed06d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7aa700d4f98ed06d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7aa700d4f98ed06d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7aa700d4f98ed06d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7aa700d4f98ed06d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7aa700d4f98ed06d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7aa700d4f98ed06d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7aa700d4f98ed06d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7aa700d4f98ed06d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7aa700d4f98ed06d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7aa700d4f98ed06d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7aa700d4f98ed06d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7aa700d4f98ed06d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7aa700d4f98ed06d)]
    fn rust_7aa700d4f98ed06d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7aa700d4f98ed06d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7aa700d4f98ed06d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AA700D4F98ED06D,
        GROUP_NAME,
        "count_rust_pattern_7aa700d4f98ed06d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7aa700d4f98ed06d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7aa700d4f98ed06d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7aa700d4f98ed06d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7aa700d4f98ed06d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7aa700d4f98ed06d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7aa700d4f98ed06d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7aa700d4f98ed06d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7aa700d4f98ed06d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7aa700d4f98ed06d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7aa700d4f98ed06d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7aa700d4f98ed06d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7aa700d4f98ed06d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7aa700d4f98ed06d)]
    fn reference_7aa700d4f98ed06d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7aa700d4f98ed06d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8513d6a028fd9e56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8513D6A028FD9E56,
        GROUP_NAME,
        "count_rust_x_0_9a_za_8513d6a028fd9e56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8513d6a028fd9e56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8513d6a028fd9e56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8513d6a028fd9e56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8513d6a028fd9e56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8513d6a028fd9e56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8513d6a028fd9e56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8513d6a028fd9e56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8513d6a028fd9e56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8513d6a028fd9e56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8513d6a028fd9e56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8513d6a028fd9e56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8513d6a028fd9e56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8513d6a028fd9e56)]
    fn rust_8513d6a028fd9e56(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8513d6a028fd9e56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8513d6a028fd9e56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8513D6A028FD9E56,
        GROUP_NAME,
        "count_rust_x_0_9a_za_8513d6a028fd9e56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8513d6a028fd9e56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8513d6a028fd9e56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8513d6a028fd9e56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8513d6a028fd9e56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8513d6a028fd9e56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8513d6a028fd9e56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8513d6a028fd9e56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8513d6a028fd9e56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8513d6a028fd9e56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8513d6a028fd9e56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8513d6a028fd9e56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8513d6a028fd9e56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8513d6a028fd9e56)]
    fn reference_8513d6a028fd9e56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8513d6a028fd9e56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86118412dd5f06a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86118412DD5F06A2,
        GROUP_NAME,
        "count_rust_x00_x20_x7f_86118412dd5f06a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86118412dd5f06a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86118412dd5f06a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86118412dd5f06a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86118412dd5f06a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86118412dd5f06a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86118412dd5f06a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86118412dd5f06a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86118412dd5f06a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86118412dd5f06a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86118412dd5f06a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86118412dd5f06a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86118412dd5f06a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86118412dd5f06a2)]
    fn rust_86118412dd5f06a2(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86118412dd5f06a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86118412dd5f06a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86118412DD5F06A2,
        GROUP_NAME,
        "count_rust_x00_x20_x7f_86118412dd5f06a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86118412dd5f06a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86118412dd5f06a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86118412dd5f06a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86118412dd5f06a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86118412dd5f06a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86118412dd5f06a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86118412dd5f06a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86118412dd5f06a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86118412dd5f06a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86118412dd5f06a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86118412dd5f06a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86118412dd5f06a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86118412dd5f06a2)]
    fn reference_86118412dd5f06a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86118412dd5f06a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c7779d8509bbdbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C7779D8509BBDBD,
        GROUP_NAME,
        "count_rust_pattern_8c7779d8509bbdbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c7779d8509bbdbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c7779d8509bbdbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c7779d8509bbdbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c7779d8509bbdbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c7779d8509bbdbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c7779d8509bbdbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c7779d8509bbdbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c7779d8509bbdbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c7779d8509bbdbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c7779d8509bbdbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c7779d8509bbdbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c7779d8509bbdbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c7779d8509bbdbd)]
    fn rust_8c7779d8509bbdbd(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c7779d8509bbdbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c7779d8509bbdbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C7779D8509BBDBD,
        GROUP_NAME,
        "count_rust_pattern_8c7779d8509bbdbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c7779d8509bbdbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c7779d8509bbdbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c7779d8509bbdbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c7779d8509bbdbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c7779d8509bbdbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c7779d8509bbdbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c7779d8509bbdbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c7779d8509bbdbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c7779d8509bbdbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c7779d8509bbdbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c7779d8509bbdbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c7779d8509bbdbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c7779d8509bbdbd)]
    fn reference_8c7779d8509bbdbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c7779d8509bbdbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cab44d385b4b33d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CAB44D385B4B33D,
        GROUP_NAME,
        "count_rust_pattern_8cab44d385b4b33d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cab44d385b4b33d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cab44d385b4b33d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cab44d385b4b33d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cab44d385b4b33d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cab44d385b4b33d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cab44d385b4b33d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cab44d385b4b33d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cab44d385b4b33d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cab44d385b4b33d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cab44d385b4b33d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cab44d385b4b33d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cab44d385b4b33d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cab44d385b4b33d)]
    fn rust_8cab44d385b4b33d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cab44d385b4b33d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cab44d385b4b33d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CAB44D385B4B33D,
        GROUP_NAME,
        "count_rust_pattern_8cab44d385b4b33d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cab44d385b4b33d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cab44d385b4b33d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cab44d385b4b33d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cab44d385b4b33d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cab44d385b4b33d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cab44d385b4b33d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cab44d385b4b33d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cab44d385b4b33d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cab44d385b4b33d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cab44d385b4b33d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cab44d385b4b33d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cab44d385b4b33d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cab44d385b4b33d)]
    fn reference_8cab44d385b4b33d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cab44d385b4b33d"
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
                criterion::BenchmarkId::new(RUST_B0B36DD79622BF78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0b36dd79622bf78(regime);
                    bencher.iter(|| rust_b0b36dd79622bf78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0B36DD79622BF78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0b36dd79622bf78(regime);
                    bencher.iter(|| reference_b0b36dd79622bf78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B42A06C3A7590684.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b42a06c3a7590684(regime);
                    bencher.iter(|| rust_b42a06c3a7590684(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B42A06C3A7590684.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b42a06c3a7590684(regime);
                    bencher.iter(|| reference_b42a06c3a7590684(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD8881494A43E32F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd8881494a43e32f(regime);
                    bencher.iter(|| rust_cd8881494a43e32f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD8881494A43E32F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd8881494a43e32f(regime);
                    bencher.iter(|| reference_cd8881494a43e32f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6ABB7D49CD7A462.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6abb7d49cd7a462(regime);
                    bencher.iter(|| rust_b6abb7d49cd7a462(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6ABB7D49CD7A462.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6abb7d49cd7a462(regime);
                    bencher.iter(|| reference_b6abb7d49cd7a462(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB00FDE3C694D3FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb00fde3c694d3fe(regime);
                    bencher.iter(|| rust_fb00fde3c694d3fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB00FDE3C694D3FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb00fde3c694d3fe(regime);
                    bencher.iter(|| reference_fb00fde3c694d3fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0030F0A7F4C68CB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0030f0a7f4c68cb6(regime);
                    bencher.iter(|| rust_0030f0a7f4c68cb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0030F0A7F4C68CB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0030f0a7f4c68cb6(regime);
                    bencher.iter(|| reference_0030f0a7f4c68cb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DD9C59C987AA2F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0dd9c59c987aa2f6(regime);
                    bencher.iter(|| rust_0dd9c59c987aa2f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DD9C59C987AA2F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0dd9c59c987aa2f6(regime);
                    bencher.iter(|| reference_0dd9c59c987aa2f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31C3E5D71D46740D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31c3e5d71d46740d(regime);
                    bencher.iter(|| rust_31c3e5d71d46740d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31C3E5D71D46740D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31c3e5d71d46740d(regime);
                    bencher.iter(|| reference_31c3e5d71d46740d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FACE5A3976A05E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4face5a3976a05e9(regime);
                    bencher.iter(|| rust_4face5a3976a05e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FACE5A3976A05E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4face5a3976a05e9(regime);
                    bencher.iter(|| reference_4face5a3976a05e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69F53C72273AB7E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69f53c72273ab7e1(regime);
                    bencher.iter(|| rust_69f53c72273ab7e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69F53C72273AB7E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69f53c72273ab7e1(regime);
                    bencher.iter(|| reference_69f53c72273ab7e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE5AE5ABE3D4AE90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de5ae5abe3d4ae90(regime);
                    bencher.iter(|| rust_de5ae5abe3d4ae90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE5AE5ABE3D4AE90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de5ae5abe3d4ae90(regime);
                    bencher.iter(|| reference_de5ae5abe3d4ae90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED04E36A6EE0E5A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed04e36a6ee0e5a2(regime);
                    bencher.iter(|| rust_ed04e36a6ee0e5a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED04E36A6EE0E5A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed04e36a6ee0e5a2(regime);
                    bencher.iter(|| reference_ed04e36a6ee0e5a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B690F9AE54606F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b690f9ae54606f6(regime);
                    bencher.iter(|| rust_2b690f9ae54606f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B690F9AE54606F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b690f9ae54606f6(regime);
                    bencher.iter(|| reference_2b690f9ae54606f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_148B0DBD21BA6BE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_148b0dbd21ba6be5(regime);
                    bencher.iter(|| rust_148b0dbd21ba6be5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_148B0DBD21BA6BE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_148b0dbd21ba6be5(regime);
                    bencher.iter(|| reference_148b0dbd21ba6be5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E6B2E80648795D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e6b2e80648795d7(regime);
                    bencher.iter(|| rust_1e6b2e80648795d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E6B2E80648795D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e6b2e80648795d7(regime);
                    bencher.iter(|| reference_1e6b2e80648795d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28EBBBA04B560D55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28ebbba04b560d55(regime);
                    bencher.iter(|| rust_28ebbba04b560d55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28EBBBA04B560D55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28ebbba04b560d55(regime);
                    bencher.iter(|| reference_28ebbba04b560d55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A322FFB7BFD861E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a322ffb7bfd861e(regime);
                    bencher.iter(|| rust_2a322ffb7bfd861e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A322FFB7BFD861E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a322ffb7bfd861e(regime);
                    bencher.iter(|| reference_2a322ffb7bfd861e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_342200E18BEAF6A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_342200e18beaf6a5(regime);
                    bencher.iter(|| rust_342200e18beaf6a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_342200E18BEAF6A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_342200e18beaf6a5(regime);
                    bencher.iter(|| reference_342200e18beaf6a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_900910E2BE4473AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_900910e2be4473ae(regime);
                    bencher.iter(|| rust_900910e2be4473ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_900910E2BE4473AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_900910e2be4473ae(regime);
                    bencher.iter(|| reference_900910e2be4473ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDB62021FDAAF9DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdb62021fdaaf9db(regime);
                    bencher.iter(|| rust_cdb62021fdaaf9db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDB62021FDAAF9DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdb62021fdaaf9db(regime);
                    bencher.iter(|| reference_cdb62021fdaaf9db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F618E798089C3F67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f618e798089c3f67(regime);
                    bencher.iter(|| rust_f618e798089c3f67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F618E798089C3F67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f618e798089c3f67(regime);
                    bencher.iter(|| reference_f618e798089c3f67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60EF324AD0D5F4E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60ef324ad0d5f4e0(regime);
                    bencher.iter(|| rust_60ef324ad0d5f4e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60EF324AD0D5F4E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60ef324ad0d5f4e0(regime);
                    bencher.iter(|| reference_60ef324ad0d5f4e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BD46D018C041528.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bd46d018c041528(regime);
                    bencher.iter(|| rust_1bd46d018c041528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BD46D018C041528.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bd46d018c041528(regime);
                    bencher.iter(|| reference_1bd46d018c041528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A581B2B7BF3B054.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a581b2b7bf3b054(regime);
                    bencher.iter(|| rust_0a581b2b7bf3b054(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A581B2B7BF3B054.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a581b2b7bf3b054(regime);
                    bencher.iter(|| reference_0a581b2b7bf3b054(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_13C137B89AF832C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13c137b89af832c1(regime);
                    bencher.iter(|| rust_13c137b89af832c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13C137B89AF832C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13c137b89af832c1(regime);
                    bencher.iter(|| reference_13c137b89af832c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15E4DB5F363498B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15e4db5f363498b0(regime);
                    bencher.iter(|| rust_15e4db5f363498b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15E4DB5F363498B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15e4db5f363498b0(regime);
                    bencher.iter(|| reference_15e4db5f363498b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6AEF946052D1F9C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6aef946052d1f9c7(regime);
                    bencher.iter(|| rust_6aef946052d1f9c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6AEF946052D1F9C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6aef946052d1f9c7(regime);
                    bencher.iter(|| reference_6aef946052d1f9c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AA700D4F98ED06D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7aa700d4f98ed06d(regime);
                    bencher.iter(|| rust_7aa700d4f98ed06d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AA700D4F98ED06D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7aa700d4f98ed06d(regime);
                    bencher.iter(|| reference_7aa700d4f98ed06d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8513D6A028FD9E56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8513d6a028fd9e56(regime);
                    bencher.iter(|| rust_8513d6a028fd9e56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8513D6A028FD9E56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8513d6a028fd9e56(regime);
                    bencher.iter(|| reference_8513d6a028fd9e56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86118412DD5F06A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86118412dd5f06a2(regime);
                    bencher.iter(|| rust_86118412dd5f06a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86118412DD5F06A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86118412dd5f06a2(regime);
                    bencher.iter(|| reference_86118412dd5f06a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C7779D8509BBDBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c7779d8509bbdbd(regime);
                    bencher.iter(|| rust_8c7779d8509bbdbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C7779D8509BBDBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c7779d8509bbdbd(regime);
                    bencher.iter(|| reference_8c7779d8509bbdbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CAB44D385B4B33D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cab44d385b4b33d(regime);
                    bencher.iter(|| rust_8cab44d385b4b33d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CAB44D385B4B33D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cab44d385b4b33d(regime);
                    bencher.iter(|| reference_8cab44d385b4b33d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_B0B36DD79622BF78 , REFERENCE_B0B36DD79622BF78 , RUST_B42A06C3A7590684 , REFERENCE_B42A06C3A7590684 , RUST_CD8881494A43E32F , REFERENCE_CD8881494A43E32F , RUST_B6ABB7D49CD7A462 , REFERENCE_B6ABB7D49CD7A462 , RUST_FB00FDE3C694D3FE , REFERENCE_FB00FDE3C694D3FE , RUST_0030F0A7F4C68CB6 , REFERENCE_0030F0A7F4C68CB6 , RUST_0DD9C59C987AA2F6 , REFERENCE_0DD9C59C987AA2F6 , RUST_31C3E5D71D46740D , REFERENCE_31C3E5D71D46740D , RUST_4FACE5A3976A05E9 , REFERENCE_4FACE5A3976A05E9 , RUST_69F53C72273AB7E1 , REFERENCE_69F53C72273AB7E1 , RUST_DE5AE5ABE3D4AE90 , REFERENCE_DE5AE5ABE3D4AE90 , RUST_ED04E36A6EE0E5A2 , REFERENCE_ED04E36A6EE0E5A2 , RUST_2B690F9AE54606F6 , REFERENCE_2B690F9AE54606F6 , RUST_148B0DBD21BA6BE5 , REFERENCE_148B0DBD21BA6BE5 , RUST_1E6B2E80648795D7 , REFERENCE_1E6B2E80648795D7 , RUST_28EBBBA04B560D55 , REFERENCE_28EBBBA04B560D55 , RUST_2A322FFB7BFD861E , REFERENCE_2A322FFB7BFD861E , RUST_342200E18BEAF6A5 , REFERENCE_342200E18BEAF6A5 , RUST_900910E2BE4473AE , REFERENCE_900910E2BE4473AE , RUST_CDB62021FDAAF9DB , REFERENCE_CDB62021FDAAF9DB , RUST_F618E798089C3F67 , REFERENCE_F618E798089C3F67 , RUST_60EF324AD0D5F4E0 , REFERENCE_60EF324AD0D5F4E0 , RUST_1BD46D018C041528 , REFERENCE_1BD46D018C041528 , RUST_0A581B2B7BF3B054 , REFERENCE_0A581B2B7BF3B054 , RUST_13C137B89AF832C1 , REFERENCE_13C137B89AF832C1 , RUST_15E4DB5F363498B0 , REFERENCE_15E4DB5F363498B0 , RUST_6AEF946052D1F9C7 , REFERENCE_6AEF946052D1F9C7 , RUST_7AA700D4F98ED06D , REFERENCE_7AA700D4F98ED06D , RUST_8513D6A028FD9E56 , REFERENCE_8513D6A028FD9E56 , RUST_86118412DD5F06A2 , REFERENCE_86118412DD5F06A2 , RUST_8C7779D8509BBDBD , REFERENCE_8C7779D8509BBDBD , RUST_8CAB44D385B4B33D , REFERENCE_8CAB44D385B4B33D] , } , } ,);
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
