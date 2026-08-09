//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_literal_ascii_001";
regexity::regex!(Native0, "\\/scomma IE7setup\\.sys", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\/scomma IE7setup\\.sys", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "Starting upgrade\\!", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "Starting upgrade\\!", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "Content-Type: multipart\\/report", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "Content-Type: multipart\\/report", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\/ASCII85Decode", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\/ASCII85Decode", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "report-type=disposition-notification",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "report-type=disposition-notification",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "darwin; arm64", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "darwin; arm64", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\[Unable to deploy\\]", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\[Unable to deploy\\]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "application", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "application", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "EspnDownloadManager", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "EspnDownloadManager", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "Opera Mobi", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "Opera Mobi", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\/Launch", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\/Launch", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "CreationDate \\(2008312053854\\)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "CreationDate \\(2008312053854\\)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "YahooMailProxy; https://help\\.yahoo\\.com/kb/yahoo-mail-proxy-SLN28749\\.html",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "YahooMailProxy; https://help\\.yahoo\\.com/kb/yahoo-mail-proxy-SLN28749\\.html",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\/FlateDecode", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\/FlateDecode", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "X11; Datanyze; Linux", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "X11; Datanyze; Linux", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "Quest Pro", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "Quest Pro", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "Nintendo WiiU", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "Nintendo WiiU", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\/Action", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\/Action", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\/stab MSVCR32\\.manifest", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\/stab MSVCR32\\.manifest", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "CrKey/", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "CrKey/", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "; Apollo Lite Build/", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "; Apollo Lite Build/", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\$\\(mms\\$target_name\\)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\$\\(mms\\$target_name\\)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\/F ", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\/F ", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "rekonq", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "rekonq", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\/scomma MSN2010\\.dll", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\/scomma MSN2010\\.dll", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\/XObject", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\/XObject", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\/scomma excel2010\\.part", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\/scomma excel2010\\.part", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\/Filespec", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\/Filespec", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\/scomma outlook2007\\.dll", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\/scomma outlook2007\\.dll", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\$\\(mms\\$source\\)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\$\\(mms\\$source\\)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\/JavaScript ", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\/JavaScript ", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "Series30Plus;", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "Series30Plus;", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6895usize,
        id: "6f6350709f9c2773",
        pattern: "\\/scomma IE7setup\\.sys",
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
        index: 5171usize,
        id: "70e513ffd075b992",
        pattern: "Starting upgrade\\!",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_HackingTeam.yar",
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
        index: 4780usize,
        id: "71e000ee2e1e30be",
        pattern: "Content-Type: multipart\\/report",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_smtp.php",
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
        index: 6816usize,
        id: "72f6803be34889e2",
        pattern: "\\/ASCII85Decode",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 13702usize,
        id: "753c760ebeb1a2ec",
        pattern: "report-type=disposition-notification",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_smtp.php",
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
        index: 13178usize,
        id: "7af93afe64b1beb3",
        pattern: "darwin; arm64",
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
        index: 7398usize,
        id: "7b76430fa0a66ef4",
        pattern: "\\[Unable to deploy\\]",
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
        index: 13072usize,
        id: "7ea73e0b3b45e385",
        pattern: "application",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2017-8045/CVE-2017-8045.rules",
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
        index: 4827usize,
        id: "815ec0eca62703ba",
        pattern: "EspnDownloadManager",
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
        index: 5038usize,
        id: "8291b4e77d956221",
        pattern: "Opera Mobi",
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
        index: 6832usize,
        id: "893a6eb13aedad57",
        pattern: "\\/Launch",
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
        index: 4788usize,
        id: "8a32aa80ec4e6646",
        pattern: "CreationDate \\(2008312053854\\)",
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
        index: 5274usize,
        id: "8ab9a053f476a68f",
        pattern: "YahooMailProxy; https://help\\.yahoo\\.com/kb/yahoo-mail-proxy-SLN28749\\.html",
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
        index: 6826usize,
        id: "8b07bcd2e19b0db4",
        pattern: "\\/FlateDecode",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 5269usize,
        id: "8e63cfc7255eb48d",
        pattern: "X11; Datanyze; Linux",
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
        index: 5100usize,
        id: "905865ee13acf4fe",
        pattern: "Quest Pro",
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
        index: 5021usize,
        id: "9064d83b91bfd566",
        pattern: "Nintendo WiiU",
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
        index: 6818usize,
        id: "94e670c49193c12e",
        pattern: "\\/Action",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 6901usize,
        id: "955883628a37a9a5",
        pattern: "\\/stab MSVCR32\\.manifest",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 4786usize,
        id: "9b8929e427e85410",
        pattern: "CrKey/",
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
        index: 3767usize,
        id: "a0076e465efb36f8",
        pattern: "; Apollo Lite Build/",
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
        index: 6295usize,
        id: "a20add58cc55a8ca",
        pattern: "\\$\\(mms\\$target_name\\)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/vms/mms2make.pl",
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
        index: 6823usize,
        id: "a312803c61590b4a",
        pattern: "\\/F ",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 13697usize,
        id: "a4924d46a4726ba7",
        pattern: "rekonq",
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
        index: 6896usize,
        id: "aad9a1de76074779",
        pattern: "\\/scomma MSN2010\\.dll",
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
        index: 6842usize,
        id: "ad520b761a11141b",
        pattern: "\\/XObject",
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
        index: 6897usize,
        id: "b0cd3916f138fb77",
        pattern: "\\/scomma excel2010\\.part",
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
        index: 6824usize,
        id: "b293ba3665fdebed",
        pattern: "\\/Filespec",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 6900usize,
        id: "b68ce186bfdf4f76",
        pattern: "\\/scomma outlook2007\\.dll",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 6293usize,
        id: "b91ce8844769e0fe",
        pattern: "\\$\\(mms\\$source\\)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/vms/mms2make.pl",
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
        index: 6830usize,
        id: "b98188c5e3d98d5d",
        pattern: "\\/JavaScript ",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 5156usize,
        id: "be7eb592742928dc",
        pattern: "Series30Plus;",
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
    fn setup_rust_6f6350709f9c2773(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F6350709F9C2773,
        GROUP_NAME,
        "count_rust_scomma_ie7setup_sys_6f6350709f9c2773"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f6350709f9c2773)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f6350709f9c2773)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f6350709f9c2773)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f6350709f9c2773)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f6350709f9c2773)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f6350709f9c2773)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f6350709f9c2773)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f6350709f9c2773)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f6350709f9c2773)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f6350709f9c2773)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f6350709f9c2773)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f6350709f9c2773)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f6350709f9c2773)]
    fn rust_6f6350709f9c2773(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f6350709f9c2773"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f6350709f9c2773(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F6350709F9C2773,
        GROUP_NAME,
        "count_rust_scomma_ie7setup_sys_6f6350709f9c2773"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f6350709f9c2773)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f6350709f9c2773)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f6350709f9c2773)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f6350709f9c2773)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f6350709f9c2773)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f6350709f9c2773)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f6350709f9c2773)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f6350709f9c2773)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f6350709f9c2773)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f6350709f9c2773)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f6350709f9c2773)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f6350709f9c2773)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f6350709f9c2773)]
    fn reference_6f6350709f9c2773(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f6350709f9c2773"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70e513ffd075b992(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70E513FFD075B992,
        GROUP_NAME,
        "count_rust_starting_upgrade_70e513ffd075b992"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70e513ffd075b992)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70e513ffd075b992)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70e513ffd075b992)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70e513ffd075b992)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70e513ffd075b992)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70e513ffd075b992)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70e513ffd075b992)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70e513ffd075b992)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70e513ffd075b992)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70e513ffd075b992)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70e513ffd075b992)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70e513ffd075b992)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70e513ffd075b992)]
    fn rust_70e513ffd075b992(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70e513ffd075b992"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70e513ffd075b992(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70E513FFD075B992,
        GROUP_NAME,
        "count_rust_starting_upgrade_70e513ffd075b992"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70e513ffd075b992)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70e513ffd075b992)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70e513ffd075b992)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70e513ffd075b992)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70e513ffd075b992)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70e513ffd075b992)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70e513ffd075b992)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70e513ffd075b992)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70e513ffd075b992)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70e513ffd075b992)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70e513ffd075b992)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70e513ffd075b992)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70e513ffd075b992)]
    fn reference_70e513ffd075b992(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70e513ffd075b992"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71e000ee2e1e30be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71E000EE2E1E30BE,
        GROUP_NAME,
        "count_rust_content_type_multipart_repor_71e000ee2e1e30be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71e000ee2e1e30be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71e000ee2e1e30be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71e000ee2e1e30be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71e000ee2e1e30be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71e000ee2e1e30be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71e000ee2e1e30be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71e000ee2e1e30be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71e000ee2e1e30be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71e000ee2e1e30be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71e000ee2e1e30be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71e000ee2e1e30be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71e000ee2e1e30be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71e000ee2e1e30be)]
    fn rust_71e000ee2e1e30be(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71e000ee2e1e30be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71e000ee2e1e30be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71E000EE2E1E30BE,
        GROUP_NAME,
        "count_rust_content_type_multipart_repor_71e000ee2e1e30be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71e000ee2e1e30be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71e000ee2e1e30be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71e000ee2e1e30be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71e000ee2e1e30be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71e000ee2e1e30be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71e000ee2e1e30be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71e000ee2e1e30be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71e000ee2e1e30be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71e000ee2e1e30be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71e000ee2e1e30be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71e000ee2e1e30be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71e000ee2e1e30be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71e000ee2e1e30be)]
    fn reference_71e000ee2e1e30be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71e000ee2e1e30be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72f6803be34889e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72F6803BE34889E2,
        GROUP_NAME,
        "count_rust_ascii85decode_72f6803be34889e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72f6803be34889e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72f6803be34889e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72f6803be34889e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72f6803be34889e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72f6803be34889e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72f6803be34889e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72f6803be34889e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72f6803be34889e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72f6803be34889e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72f6803be34889e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72f6803be34889e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72f6803be34889e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72f6803be34889e2)]
    fn rust_72f6803be34889e2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72f6803be34889e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72f6803be34889e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72F6803BE34889E2,
        GROUP_NAME,
        "count_rust_ascii85decode_72f6803be34889e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72f6803be34889e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72f6803be34889e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72f6803be34889e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72f6803be34889e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72f6803be34889e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72f6803be34889e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72f6803be34889e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72f6803be34889e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72f6803be34889e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72f6803be34889e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72f6803be34889e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72f6803be34889e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72f6803be34889e2)]
    fn reference_72f6803be34889e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72f6803be34889e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_753c760ebeb1a2ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_753C760EBEB1A2EC,
        GROUP_NAME,
        "count_rust_report_type_disposition_noti_753c760ebeb1a2ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_753c760ebeb1a2ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_753c760ebeb1a2ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_753c760ebeb1a2ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_753c760ebeb1a2ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_753c760ebeb1a2ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_753c760ebeb1a2ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_753c760ebeb1a2ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_753c760ebeb1a2ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_753c760ebeb1a2ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_753c760ebeb1a2ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_753c760ebeb1a2ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_753c760ebeb1a2ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_753c760ebeb1a2ec)]
    fn rust_753c760ebeb1a2ec(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_753c760ebeb1a2ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_753c760ebeb1a2ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_753C760EBEB1A2EC,
        GROUP_NAME,
        "count_rust_report_type_disposition_noti_753c760ebeb1a2ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_753c760ebeb1a2ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_753c760ebeb1a2ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_753c760ebeb1a2ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_753c760ebeb1a2ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_753c760ebeb1a2ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_753c760ebeb1a2ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_753c760ebeb1a2ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_753c760ebeb1a2ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_753c760ebeb1a2ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_753c760ebeb1a2ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_753c760ebeb1a2ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_753c760ebeb1a2ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_753c760ebeb1a2ec)]
    fn reference_753c760ebeb1a2ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_753c760ebeb1a2ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7af93afe64b1beb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7AF93AFE64B1BEB3,
        GROUP_NAME,
        "count_rust_darwin_arm64_7af93afe64b1beb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7af93afe64b1beb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7af93afe64b1beb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7af93afe64b1beb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7af93afe64b1beb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7af93afe64b1beb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7af93afe64b1beb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7af93afe64b1beb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7af93afe64b1beb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7af93afe64b1beb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7af93afe64b1beb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7af93afe64b1beb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7af93afe64b1beb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7af93afe64b1beb3)]
    fn rust_7af93afe64b1beb3(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7af93afe64b1beb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7af93afe64b1beb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AF93AFE64B1BEB3,
        GROUP_NAME,
        "count_rust_darwin_arm64_7af93afe64b1beb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7af93afe64b1beb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7af93afe64b1beb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7af93afe64b1beb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7af93afe64b1beb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7af93afe64b1beb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7af93afe64b1beb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7af93afe64b1beb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7af93afe64b1beb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7af93afe64b1beb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7af93afe64b1beb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7af93afe64b1beb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7af93afe64b1beb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7af93afe64b1beb3)]
    fn reference_7af93afe64b1beb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7af93afe64b1beb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b76430fa0a66ef4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B76430FA0A66EF4,
        GROUP_NAME,
        "count_rust_unable_to_deploy_7b76430fa0a66ef4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b76430fa0a66ef4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b76430fa0a66ef4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b76430fa0a66ef4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b76430fa0a66ef4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b76430fa0a66ef4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b76430fa0a66ef4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b76430fa0a66ef4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b76430fa0a66ef4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b76430fa0a66ef4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b76430fa0a66ef4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b76430fa0a66ef4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b76430fa0a66ef4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b76430fa0a66ef4)]
    fn rust_7b76430fa0a66ef4(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b76430fa0a66ef4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b76430fa0a66ef4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B76430FA0A66EF4,
        GROUP_NAME,
        "count_rust_unable_to_deploy_7b76430fa0a66ef4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b76430fa0a66ef4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b76430fa0a66ef4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b76430fa0a66ef4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b76430fa0a66ef4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b76430fa0a66ef4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b76430fa0a66ef4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b76430fa0a66ef4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b76430fa0a66ef4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b76430fa0a66ef4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b76430fa0a66ef4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b76430fa0a66ef4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b76430fa0a66ef4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b76430fa0a66ef4)]
    fn reference_7b76430fa0a66ef4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b76430fa0a66ef4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ea73e0b3b45e385(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EA73E0B3B45E385,
        GROUP_NAME,
        "count_rust_application_7ea73e0b3b45e385"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ea73e0b3b45e385)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ea73e0b3b45e385)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ea73e0b3b45e385)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ea73e0b3b45e385)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ea73e0b3b45e385)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ea73e0b3b45e385)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ea73e0b3b45e385)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ea73e0b3b45e385)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ea73e0b3b45e385)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ea73e0b3b45e385)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ea73e0b3b45e385)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ea73e0b3b45e385)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ea73e0b3b45e385)]
    fn rust_7ea73e0b3b45e385(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ea73e0b3b45e385"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ea73e0b3b45e385(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EA73E0B3B45E385,
        GROUP_NAME,
        "count_rust_application_7ea73e0b3b45e385"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ea73e0b3b45e385)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ea73e0b3b45e385)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ea73e0b3b45e385)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ea73e0b3b45e385)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ea73e0b3b45e385)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ea73e0b3b45e385)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ea73e0b3b45e385)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ea73e0b3b45e385)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ea73e0b3b45e385)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ea73e0b3b45e385)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ea73e0b3b45e385)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ea73e0b3b45e385)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ea73e0b3b45e385)]
    fn reference_7ea73e0b3b45e385(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ea73e0b3b45e385"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_815ec0eca62703ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_815EC0ECA62703BA,
        GROUP_NAME,
        "count_rust_espndownloadmanager_815ec0eca62703ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_815ec0eca62703ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_815ec0eca62703ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_815ec0eca62703ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_815ec0eca62703ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_815ec0eca62703ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_815ec0eca62703ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_815ec0eca62703ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_815ec0eca62703ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_815ec0eca62703ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_815ec0eca62703ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_815ec0eca62703ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_815ec0eca62703ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_815ec0eca62703ba)]
    fn rust_815ec0eca62703ba(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_815ec0eca62703ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_815ec0eca62703ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_815EC0ECA62703BA,
        GROUP_NAME,
        "count_rust_espndownloadmanager_815ec0eca62703ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_815ec0eca62703ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_815ec0eca62703ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_815ec0eca62703ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_815ec0eca62703ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_815ec0eca62703ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_815ec0eca62703ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_815ec0eca62703ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_815ec0eca62703ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_815ec0eca62703ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_815ec0eca62703ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_815ec0eca62703ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_815ec0eca62703ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_815ec0eca62703ba)]
    fn reference_815ec0eca62703ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_815ec0eca62703ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8291b4e77d956221(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8291B4E77D956221,
        GROUP_NAME,
        "count_rust_opera_mobi_8291b4e77d956221"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8291b4e77d956221)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8291b4e77d956221)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8291b4e77d956221)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8291b4e77d956221)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8291b4e77d956221)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8291b4e77d956221)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8291b4e77d956221)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8291b4e77d956221)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8291b4e77d956221)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8291b4e77d956221)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8291b4e77d956221)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8291b4e77d956221)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8291b4e77d956221)]
    fn rust_8291b4e77d956221(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8291b4e77d956221"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8291b4e77d956221(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8291B4E77D956221,
        GROUP_NAME,
        "count_rust_opera_mobi_8291b4e77d956221"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8291b4e77d956221)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8291b4e77d956221)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8291b4e77d956221)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8291b4e77d956221)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8291b4e77d956221)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8291b4e77d956221)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8291b4e77d956221)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8291b4e77d956221)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8291b4e77d956221)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8291b4e77d956221)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8291b4e77d956221)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8291b4e77d956221)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8291b4e77d956221)]
    fn reference_8291b4e77d956221(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8291b4e77d956221"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_893a6eb13aedad57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_893A6EB13AEDAD57,
        GROUP_NAME,
        "count_rust_launch_893a6eb13aedad57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_893a6eb13aedad57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_893a6eb13aedad57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_893a6eb13aedad57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_893a6eb13aedad57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_893a6eb13aedad57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_893a6eb13aedad57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_893a6eb13aedad57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_893a6eb13aedad57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_893a6eb13aedad57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_893a6eb13aedad57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_893a6eb13aedad57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_893a6eb13aedad57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_893a6eb13aedad57)]
    fn rust_893a6eb13aedad57(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_893a6eb13aedad57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_893a6eb13aedad57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_893A6EB13AEDAD57,
        GROUP_NAME,
        "count_rust_launch_893a6eb13aedad57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_893a6eb13aedad57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_893a6eb13aedad57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_893a6eb13aedad57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_893a6eb13aedad57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_893a6eb13aedad57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_893a6eb13aedad57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_893a6eb13aedad57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_893a6eb13aedad57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_893a6eb13aedad57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_893a6eb13aedad57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_893a6eb13aedad57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_893a6eb13aedad57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_893a6eb13aedad57)]
    fn reference_893a6eb13aedad57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_893a6eb13aedad57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a32aa80ec4e6646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A32AA80EC4E6646,
        GROUP_NAME,
        "count_rust_creationdate_2008312053854_8a32aa80ec4e6646"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a32aa80ec4e6646)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a32aa80ec4e6646)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a32aa80ec4e6646)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a32aa80ec4e6646)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a32aa80ec4e6646)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a32aa80ec4e6646)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a32aa80ec4e6646)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a32aa80ec4e6646)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a32aa80ec4e6646)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a32aa80ec4e6646)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a32aa80ec4e6646)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a32aa80ec4e6646)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a32aa80ec4e6646)]
    fn rust_8a32aa80ec4e6646(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a32aa80ec4e6646"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a32aa80ec4e6646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A32AA80EC4E6646,
        GROUP_NAME,
        "count_rust_creationdate_2008312053854_8a32aa80ec4e6646"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a32aa80ec4e6646)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a32aa80ec4e6646)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a32aa80ec4e6646)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a32aa80ec4e6646)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a32aa80ec4e6646)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a32aa80ec4e6646)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a32aa80ec4e6646)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a32aa80ec4e6646)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a32aa80ec4e6646)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a32aa80ec4e6646)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a32aa80ec4e6646)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a32aa80ec4e6646)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a32aa80ec4e6646)]
    fn reference_8a32aa80ec4e6646(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a32aa80ec4e6646"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ab9a053f476a68f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8AB9A053F476A68F,
        GROUP_NAME,
        "count_rust_yahoomailproxy_https_help_ya_8ab9a053f476a68f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ab9a053f476a68f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ab9a053f476a68f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ab9a053f476a68f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ab9a053f476a68f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ab9a053f476a68f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ab9a053f476a68f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ab9a053f476a68f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ab9a053f476a68f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ab9a053f476a68f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ab9a053f476a68f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ab9a053f476a68f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ab9a053f476a68f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ab9a053f476a68f)]
    fn rust_8ab9a053f476a68f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ab9a053f476a68f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ab9a053f476a68f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8AB9A053F476A68F,
        GROUP_NAME,
        "count_rust_yahoomailproxy_https_help_ya_8ab9a053f476a68f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ab9a053f476a68f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ab9a053f476a68f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ab9a053f476a68f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ab9a053f476a68f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ab9a053f476a68f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ab9a053f476a68f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ab9a053f476a68f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ab9a053f476a68f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ab9a053f476a68f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ab9a053f476a68f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ab9a053f476a68f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ab9a053f476a68f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ab9a053f476a68f)]
    fn reference_8ab9a053f476a68f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ab9a053f476a68f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b07bcd2e19b0db4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B07BCD2E19B0DB4,
        GROUP_NAME,
        "count_rust_flatedecode_8b07bcd2e19b0db4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b07bcd2e19b0db4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b07bcd2e19b0db4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b07bcd2e19b0db4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b07bcd2e19b0db4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b07bcd2e19b0db4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b07bcd2e19b0db4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b07bcd2e19b0db4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b07bcd2e19b0db4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b07bcd2e19b0db4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b07bcd2e19b0db4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b07bcd2e19b0db4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b07bcd2e19b0db4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b07bcd2e19b0db4)]
    fn rust_8b07bcd2e19b0db4(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b07bcd2e19b0db4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b07bcd2e19b0db4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B07BCD2E19B0DB4,
        GROUP_NAME,
        "count_rust_flatedecode_8b07bcd2e19b0db4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b07bcd2e19b0db4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b07bcd2e19b0db4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b07bcd2e19b0db4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b07bcd2e19b0db4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b07bcd2e19b0db4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b07bcd2e19b0db4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b07bcd2e19b0db4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b07bcd2e19b0db4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b07bcd2e19b0db4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b07bcd2e19b0db4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b07bcd2e19b0db4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b07bcd2e19b0db4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b07bcd2e19b0db4)]
    fn reference_8b07bcd2e19b0db4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b07bcd2e19b0db4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e63cfc7255eb48d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E63CFC7255EB48D,
        GROUP_NAME,
        "count_rust_x11_datanyze_linux_8e63cfc7255eb48d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e63cfc7255eb48d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e63cfc7255eb48d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e63cfc7255eb48d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e63cfc7255eb48d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e63cfc7255eb48d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e63cfc7255eb48d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e63cfc7255eb48d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e63cfc7255eb48d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e63cfc7255eb48d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e63cfc7255eb48d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e63cfc7255eb48d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e63cfc7255eb48d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e63cfc7255eb48d)]
    fn rust_8e63cfc7255eb48d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e63cfc7255eb48d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e63cfc7255eb48d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E63CFC7255EB48D,
        GROUP_NAME,
        "count_rust_x11_datanyze_linux_8e63cfc7255eb48d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e63cfc7255eb48d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e63cfc7255eb48d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e63cfc7255eb48d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e63cfc7255eb48d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e63cfc7255eb48d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e63cfc7255eb48d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e63cfc7255eb48d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e63cfc7255eb48d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e63cfc7255eb48d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e63cfc7255eb48d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e63cfc7255eb48d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e63cfc7255eb48d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e63cfc7255eb48d)]
    fn reference_8e63cfc7255eb48d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e63cfc7255eb48d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_905865ee13acf4fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_905865EE13ACF4FE,
        GROUP_NAME,
        "count_rust_quest_pro_905865ee13acf4fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_905865ee13acf4fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_905865ee13acf4fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_905865ee13acf4fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_905865ee13acf4fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_905865ee13acf4fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_905865ee13acf4fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_905865ee13acf4fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_905865ee13acf4fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_905865ee13acf4fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_905865ee13acf4fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_905865ee13acf4fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_905865ee13acf4fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_905865ee13acf4fe)]
    fn rust_905865ee13acf4fe(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_905865ee13acf4fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_905865ee13acf4fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_905865EE13ACF4FE,
        GROUP_NAME,
        "count_rust_quest_pro_905865ee13acf4fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_905865ee13acf4fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_905865ee13acf4fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_905865ee13acf4fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_905865ee13acf4fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_905865ee13acf4fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_905865ee13acf4fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_905865ee13acf4fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_905865ee13acf4fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_905865ee13acf4fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_905865ee13acf4fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_905865ee13acf4fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_905865ee13acf4fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_905865ee13acf4fe)]
    fn reference_905865ee13acf4fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_905865ee13acf4fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9064d83b91bfd566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9064D83B91BFD566,
        GROUP_NAME,
        "count_rust_nintendo_wiiu_9064d83b91bfd566"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9064d83b91bfd566)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9064d83b91bfd566)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9064d83b91bfd566)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9064d83b91bfd566)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9064d83b91bfd566)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9064d83b91bfd566)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9064d83b91bfd566)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9064d83b91bfd566)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9064d83b91bfd566)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9064d83b91bfd566)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9064d83b91bfd566)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9064d83b91bfd566)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9064d83b91bfd566)]
    fn rust_9064d83b91bfd566(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9064d83b91bfd566"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9064d83b91bfd566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9064D83B91BFD566,
        GROUP_NAME,
        "count_rust_nintendo_wiiu_9064d83b91bfd566"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9064d83b91bfd566)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9064d83b91bfd566)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9064d83b91bfd566)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9064d83b91bfd566)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9064d83b91bfd566)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9064d83b91bfd566)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9064d83b91bfd566)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9064d83b91bfd566)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9064d83b91bfd566)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9064d83b91bfd566)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9064d83b91bfd566)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9064d83b91bfd566)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9064d83b91bfd566)]
    fn reference_9064d83b91bfd566(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9064d83b91bfd566"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94e670c49193c12e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94E670C49193C12E,
        GROUP_NAME,
        "count_rust_action_94e670c49193c12e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94e670c49193c12e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94e670c49193c12e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94e670c49193c12e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94e670c49193c12e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94e670c49193c12e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94e670c49193c12e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94e670c49193c12e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94e670c49193c12e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94e670c49193c12e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94e670c49193c12e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94e670c49193c12e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94e670c49193c12e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94e670c49193c12e)]
    fn rust_94e670c49193c12e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94e670c49193c12e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94e670c49193c12e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94E670C49193C12E,
        GROUP_NAME,
        "count_rust_action_94e670c49193c12e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94e670c49193c12e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94e670c49193c12e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94e670c49193c12e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94e670c49193c12e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94e670c49193c12e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94e670c49193c12e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94e670c49193c12e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94e670c49193c12e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94e670c49193c12e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94e670c49193c12e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94e670c49193c12e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94e670c49193c12e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94e670c49193c12e)]
    fn reference_94e670c49193c12e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94e670c49193c12e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_955883628a37a9a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_955883628A37A9A5,
        GROUP_NAME,
        "count_rust_stab_msvcr32_manifest_955883628a37a9a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_955883628a37a9a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_955883628a37a9a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_955883628a37a9a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_955883628a37a9a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_955883628a37a9a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_955883628a37a9a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_955883628a37a9a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_955883628a37a9a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_955883628a37a9a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_955883628a37a9a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_955883628a37a9a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_955883628a37a9a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_955883628a37a9a5)]
    fn rust_955883628a37a9a5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_955883628a37a9a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_955883628a37a9a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_955883628A37A9A5,
        GROUP_NAME,
        "count_rust_stab_msvcr32_manifest_955883628a37a9a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_955883628a37a9a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_955883628a37a9a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_955883628a37a9a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_955883628a37a9a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_955883628a37a9a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_955883628a37a9a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_955883628a37a9a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_955883628a37a9a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_955883628a37a9a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_955883628a37a9a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_955883628a37a9a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_955883628a37a9a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_955883628a37a9a5)]
    fn reference_955883628a37a9a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_955883628a37a9a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b8929e427e85410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9B8929E427E85410, GROUP_NAME, "count_rust_crkey_9b8929e427e85410")]
    #[bench::empty(args = (0usize), setup = setup_rust_9b8929e427e85410)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b8929e427e85410)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b8929e427e85410)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b8929e427e85410)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b8929e427e85410)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b8929e427e85410)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b8929e427e85410)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b8929e427e85410)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b8929e427e85410)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b8929e427e85410)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b8929e427e85410)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b8929e427e85410)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b8929e427e85410)]
    fn rust_9b8929e427e85410(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b8929e427e85410"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b8929e427e85410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B8929E427E85410,
        GROUP_NAME,
        "count_rust_crkey_9b8929e427e85410"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b8929e427e85410)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b8929e427e85410)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b8929e427e85410)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b8929e427e85410)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b8929e427e85410)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b8929e427e85410)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b8929e427e85410)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b8929e427e85410)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b8929e427e85410)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b8929e427e85410)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b8929e427e85410)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b8929e427e85410)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b8929e427e85410)]
    fn reference_9b8929e427e85410(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b8929e427e85410"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0076e465efb36f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0076E465EFB36F8,
        GROUP_NAME,
        "count_rust_apollo_lite_build_a0076e465efb36f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0076e465efb36f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0076e465efb36f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0076e465efb36f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0076e465efb36f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0076e465efb36f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0076e465efb36f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0076e465efb36f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0076e465efb36f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0076e465efb36f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0076e465efb36f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0076e465efb36f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0076e465efb36f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0076e465efb36f8)]
    fn rust_a0076e465efb36f8(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0076e465efb36f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0076e465efb36f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0076E465EFB36F8,
        GROUP_NAME,
        "count_rust_apollo_lite_build_a0076e465efb36f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0076e465efb36f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0076e465efb36f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0076e465efb36f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0076e465efb36f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0076e465efb36f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0076e465efb36f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0076e465efb36f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0076e465efb36f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0076e465efb36f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0076e465efb36f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0076e465efb36f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0076e465efb36f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0076e465efb36f8)]
    fn reference_a0076e465efb36f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0076e465efb36f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a20add58cc55a8ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A20ADD58CC55A8CA,
        GROUP_NAME,
        "count_rust_mms_target_name_a20add58cc55a8ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a20add58cc55a8ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a20add58cc55a8ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a20add58cc55a8ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a20add58cc55a8ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a20add58cc55a8ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a20add58cc55a8ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a20add58cc55a8ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a20add58cc55a8ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a20add58cc55a8ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a20add58cc55a8ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a20add58cc55a8ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a20add58cc55a8ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a20add58cc55a8ca)]
    fn rust_a20add58cc55a8ca(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a20add58cc55a8ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a20add58cc55a8ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A20ADD58CC55A8CA,
        GROUP_NAME,
        "count_rust_mms_target_name_a20add58cc55a8ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a20add58cc55a8ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a20add58cc55a8ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a20add58cc55a8ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a20add58cc55a8ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a20add58cc55a8ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a20add58cc55a8ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a20add58cc55a8ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a20add58cc55a8ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a20add58cc55a8ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a20add58cc55a8ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a20add58cc55a8ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a20add58cc55a8ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a20add58cc55a8ca)]
    fn reference_a20add58cc55a8ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a20add58cc55a8ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a312803c61590b4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A312803C61590B4A, GROUP_NAME, "count_rust_f_a312803c61590b4a")]
    #[bench::empty(args = (0usize), setup = setup_rust_a312803c61590b4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a312803c61590b4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a312803c61590b4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a312803c61590b4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a312803c61590b4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a312803c61590b4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a312803c61590b4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a312803c61590b4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a312803c61590b4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a312803c61590b4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a312803c61590b4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a312803c61590b4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a312803c61590b4a)]
    fn rust_a312803c61590b4a(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a312803c61590b4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a312803c61590b4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A312803C61590B4A,
        GROUP_NAME,
        "count_rust_f_a312803c61590b4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a312803c61590b4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a312803c61590b4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a312803c61590b4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a312803c61590b4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a312803c61590b4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a312803c61590b4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a312803c61590b4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a312803c61590b4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a312803c61590b4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a312803c61590b4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a312803c61590b4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a312803c61590b4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a312803c61590b4a)]
    fn reference_a312803c61590b4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a312803c61590b4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4924d46a4726ba7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4924D46A4726BA7,
        GROUP_NAME,
        "count_rust_rekonq_a4924d46a4726ba7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4924d46a4726ba7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4924d46a4726ba7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4924d46a4726ba7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4924d46a4726ba7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4924d46a4726ba7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4924d46a4726ba7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4924d46a4726ba7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4924d46a4726ba7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4924d46a4726ba7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4924d46a4726ba7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4924d46a4726ba7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4924d46a4726ba7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4924d46a4726ba7)]
    fn rust_a4924d46a4726ba7(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4924d46a4726ba7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4924d46a4726ba7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4924D46A4726BA7,
        GROUP_NAME,
        "count_rust_rekonq_a4924d46a4726ba7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4924d46a4726ba7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4924d46a4726ba7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4924d46a4726ba7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4924d46a4726ba7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4924d46a4726ba7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4924d46a4726ba7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4924d46a4726ba7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4924d46a4726ba7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4924d46a4726ba7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4924d46a4726ba7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4924d46a4726ba7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4924d46a4726ba7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4924d46a4726ba7)]
    fn reference_a4924d46a4726ba7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4924d46a4726ba7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aad9a1de76074779(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAD9A1DE76074779,
        GROUP_NAME,
        "count_rust_scomma_msn2010_dll_aad9a1de76074779"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aad9a1de76074779)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aad9a1de76074779)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aad9a1de76074779)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aad9a1de76074779)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aad9a1de76074779)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aad9a1de76074779)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aad9a1de76074779)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aad9a1de76074779)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aad9a1de76074779)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aad9a1de76074779)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aad9a1de76074779)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aad9a1de76074779)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aad9a1de76074779)]
    fn rust_aad9a1de76074779(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aad9a1de76074779"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aad9a1de76074779(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAD9A1DE76074779,
        GROUP_NAME,
        "count_rust_scomma_msn2010_dll_aad9a1de76074779"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aad9a1de76074779)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aad9a1de76074779)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aad9a1de76074779)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aad9a1de76074779)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aad9a1de76074779)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aad9a1de76074779)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aad9a1de76074779)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aad9a1de76074779)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aad9a1de76074779)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aad9a1de76074779)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aad9a1de76074779)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aad9a1de76074779)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aad9a1de76074779)]
    fn reference_aad9a1de76074779(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aad9a1de76074779"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad520b761a11141b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD520B761A11141B,
        GROUP_NAME,
        "count_rust_xobject_ad520b761a11141b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad520b761a11141b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad520b761a11141b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad520b761a11141b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad520b761a11141b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad520b761a11141b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad520b761a11141b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad520b761a11141b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad520b761a11141b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad520b761a11141b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad520b761a11141b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad520b761a11141b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad520b761a11141b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad520b761a11141b)]
    fn rust_ad520b761a11141b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad520b761a11141b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad520b761a11141b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD520B761A11141B,
        GROUP_NAME,
        "count_rust_xobject_ad520b761a11141b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad520b761a11141b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad520b761a11141b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad520b761a11141b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad520b761a11141b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad520b761a11141b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad520b761a11141b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad520b761a11141b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad520b761a11141b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad520b761a11141b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad520b761a11141b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad520b761a11141b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad520b761a11141b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad520b761a11141b)]
    fn reference_ad520b761a11141b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad520b761a11141b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0cd3916f138fb77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0CD3916F138FB77,
        GROUP_NAME,
        "count_rust_scomma_excel2010_part_b0cd3916f138fb77"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0cd3916f138fb77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0cd3916f138fb77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0cd3916f138fb77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0cd3916f138fb77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0cd3916f138fb77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0cd3916f138fb77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0cd3916f138fb77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0cd3916f138fb77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0cd3916f138fb77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0cd3916f138fb77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0cd3916f138fb77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0cd3916f138fb77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0cd3916f138fb77)]
    fn rust_b0cd3916f138fb77(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0cd3916f138fb77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0cd3916f138fb77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0CD3916F138FB77,
        GROUP_NAME,
        "count_rust_scomma_excel2010_part_b0cd3916f138fb77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0cd3916f138fb77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0cd3916f138fb77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0cd3916f138fb77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0cd3916f138fb77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0cd3916f138fb77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0cd3916f138fb77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0cd3916f138fb77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0cd3916f138fb77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0cd3916f138fb77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0cd3916f138fb77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0cd3916f138fb77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0cd3916f138fb77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0cd3916f138fb77)]
    fn reference_b0cd3916f138fb77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0cd3916f138fb77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b293ba3665fdebed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B293BA3665FDEBED,
        GROUP_NAME,
        "count_rust_filespec_b293ba3665fdebed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b293ba3665fdebed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b293ba3665fdebed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b293ba3665fdebed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b293ba3665fdebed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b293ba3665fdebed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b293ba3665fdebed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b293ba3665fdebed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b293ba3665fdebed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b293ba3665fdebed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b293ba3665fdebed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b293ba3665fdebed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b293ba3665fdebed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b293ba3665fdebed)]
    fn rust_b293ba3665fdebed(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b293ba3665fdebed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b293ba3665fdebed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B293BA3665FDEBED,
        GROUP_NAME,
        "count_rust_filespec_b293ba3665fdebed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b293ba3665fdebed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b293ba3665fdebed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b293ba3665fdebed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b293ba3665fdebed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b293ba3665fdebed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b293ba3665fdebed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b293ba3665fdebed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b293ba3665fdebed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b293ba3665fdebed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b293ba3665fdebed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b293ba3665fdebed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b293ba3665fdebed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b293ba3665fdebed)]
    fn reference_b293ba3665fdebed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b293ba3665fdebed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b68ce186bfdf4f76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B68CE186BFDF4F76,
        GROUP_NAME,
        "count_rust_scomma_outlook2007_dll_b68ce186bfdf4f76"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b68ce186bfdf4f76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b68ce186bfdf4f76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b68ce186bfdf4f76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b68ce186bfdf4f76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b68ce186bfdf4f76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b68ce186bfdf4f76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b68ce186bfdf4f76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b68ce186bfdf4f76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b68ce186bfdf4f76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b68ce186bfdf4f76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b68ce186bfdf4f76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b68ce186bfdf4f76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b68ce186bfdf4f76)]
    fn rust_b68ce186bfdf4f76(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b68ce186bfdf4f76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b68ce186bfdf4f76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B68CE186BFDF4F76,
        GROUP_NAME,
        "count_rust_scomma_outlook2007_dll_b68ce186bfdf4f76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b68ce186bfdf4f76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b68ce186bfdf4f76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b68ce186bfdf4f76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b68ce186bfdf4f76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b68ce186bfdf4f76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b68ce186bfdf4f76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b68ce186bfdf4f76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b68ce186bfdf4f76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b68ce186bfdf4f76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b68ce186bfdf4f76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b68ce186bfdf4f76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b68ce186bfdf4f76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b68ce186bfdf4f76)]
    fn reference_b68ce186bfdf4f76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b68ce186bfdf4f76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b91ce8844769e0fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B91CE8844769E0FE,
        GROUP_NAME,
        "count_rust_mms_source_b91ce8844769e0fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b91ce8844769e0fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b91ce8844769e0fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b91ce8844769e0fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b91ce8844769e0fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b91ce8844769e0fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b91ce8844769e0fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b91ce8844769e0fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b91ce8844769e0fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b91ce8844769e0fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b91ce8844769e0fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b91ce8844769e0fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b91ce8844769e0fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b91ce8844769e0fe)]
    fn rust_b91ce8844769e0fe(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b91ce8844769e0fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b91ce8844769e0fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B91CE8844769E0FE,
        GROUP_NAME,
        "count_rust_mms_source_b91ce8844769e0fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b91ce8844769e0fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b91ce8844769e0fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b91ce8844769e0fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b91ce8844769e0fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b91ce8844769e0fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b91ce8844769e0fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b91ce8844769e0fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b91ce8844769e0fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b91ce8844769e0fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b91ce8844769e0fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b91ce8844769e0fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b91ce8844769e0fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b91ce8844769e0fe)]
    fn reference_b91ce8844769e0fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b91ce8844769e0fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b98188c5e3d98d5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B98188C5E3D98D5D,
        GROUP_NAME,
        "count_rust_javascript_b98188c5e3d98d5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b98188c5e3d98d5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b98188c5e3d98d5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b98188c5e3d98d5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b98188c5e3d98d5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b98188c5e3d98d5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b98188c5e3d98d5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b98188c5e3d98d5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b98188c5e3d98d5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b98188c5e3d98d5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b98188c5e3d98d5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b98188c5e3d98d5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b98188c5e3d98d5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b98188c5e3d98d5d)]
    fn rust_b98188c5e3d98d5d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b98188c5e3d98d5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b98188c5e3d98d5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B98188C5E3D98D5D,
        GROUP_NAME,
        "count_rust_javascript_b98188c5e3d98d5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b98188c5e3d98d5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b98188c5e3d98d5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b98188c5e3d98d5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b98188c5e3d98d5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b98188c5e3d98d5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b98188c5e3d98d5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b98188c5e3d98d5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b98188c5e3d98d5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b98188c5e3d98d5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b98188c5e3d98d5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b98188c5e3d98d5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b98188c5e3d98d5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b98188c5e3d98d5d)]
    fn reference_b98188c5e3d98d5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b98188c5e3d98d5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be7eb592742928dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE7EB592742928DC,
        GROUP_NAME,
        "count_rust_series30plus_be7eb592742928dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be7eb592742928dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be7eb592742928dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be7eb592742928dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be7eb592742928dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be7eb592742928dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be7eb592742928dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be7eb592742928dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be7eb592742928dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be7eb592742928dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be7eb592742928dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be7eb592742928dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be7eb592742928dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be7eb592742928dc)]
    fn rust_be7eb592742928dc(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be7eb592742928dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be7eb592742928dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE7EB592742928DC,
        GROUP_NAME,
        "count_rust_series30plus_be7eb592742928dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be7eb592742928dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be7eb592742928dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be7eb592742928dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be7eb592742928dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be7eb592742928dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be7eb592742928dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be7eb592742928dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be7eb592742928dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be7eb592742928dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be7eb592742928dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be7eb592742928dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be7eb592742928dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be7eb592742928dc)]
    fn reference_be7eb592742928dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be7eb592742928dc"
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
                criterion::BenchmarkId::new(RUST_6F6350709F9C2773.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f6350709f9c2773(regime);
                    bencher.iter(|| rust_6f6350709f9c2773(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F6350709F9C2773.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f6350709f9c2773(regime);
                    bencher.iter(|| reference_6f6350709f9c2773(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70E513FFD075B992.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70e513ffd075b992(regime);
                    bencher.iter(|| rust_70e513ffd075b992(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70E513FFD075B992.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70e513ffd075b992(regime);
                    bencher.iter(|| reference_70e513ffd075b992(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71E000EE2E1E30BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71e000ee2e1e30be(regime);
                    bencher.iter(|| rust_71e000ee2e1e30be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71E000EE2E1E30BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71e000ee2e1e30be(regime);
                    bencher.iter(|| reference_71e000ee2e1e30be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72F6803BE34889E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72f6803be34889e2(regime);
                    bencher.iter(|| rust_72f6803be34889e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72F6803BE34889E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72f6803be34889e2(regime);
                    bencher.iter(|| reference_72f6803be34889e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_753C760EBEB1A2EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_753c760ebeb1a2ec(regime);
                    bencher.iter(|| rust_753c760ebeb1a2ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_753C760EBEB1A2EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_753c760ebeb1a2ec(regime);
                    bencher.iter(|| reference_753c760ebeb1a2ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AF93AFE64B1BEB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7af93afe64b1beb3(regime);
                    bencher.iter(|| rust_7af93afe64b1beb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AF93AFE64B1BEB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7af93afe64b1beb3(regime);
                    bencher.iter(|| reference_7af93afe64b1beb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B76430FA0A66EF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b76430fa0a66ef4(regime);
                    bencher.iter(|| rust_7b76430fa0a66ef4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B76430FA0A66EF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b76430fa0a66ef4(regime);
                    bencher.iter(|| reference_7b76430fa0a66ef4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EA73E0B3B45E385.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ea73e0b3b45e385(regime);
                    bencher.iter(|| rust_7ea73e0b3b45e385(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EA73E0B3B45E385.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ea73e0b3b45e385(regime);
                    bencher.iter(|| reference_7ea73e0b3b45e385(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_815EC0ECA62703BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_815ec0eca62703ba(regime);
                    bencher.iter(|| rust_815ec0eca62703ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_815EC0ECA62703BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_815ec0eca62703ba(regime);
                    bencher.iter(|| reference_815ec0eca62703ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8291B4E77D956221.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8291b4e77d956221(regime);
                    bencher.iter(|| rust_8291b4e77d956221(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8291B4E77D956221.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8291b4e77d956221(regime);
                    bencher.iter(|| reference_8291b4e77d956221(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_893A6EB13AEDAD57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_893a6eb13aedad57(regime);
                    bencher.iter(|| rust_893a6eb13aedad57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_893A6EB13AEDAD57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_893a6eb13aedad57(regime);
                    bencher.iter(|| reference_893a6eb13aedad57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A32AA80EC4E6646.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a32aa80ec4e6646(regime);
                    bencher.iter(|| rust_8a32aa80ec4e6646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A32AA80EC4E6646.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a32aa80ec4e6646(regime);
                    bencher.iter(|| reference_8a32aa80ec4e6646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8AB9A053F476A68F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ab9a053f476a68f(regime);
                    bencher.iter(|| rust_8ab9a053f476a68f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8AB9A053F476A68F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ab9a053f476a68f(regime);
                    bencher.iter(|| reference_8ab9a053f476a68f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B07BCD2E19B0DB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b07bcd2e19b0db4(regime);
                    bencher.iter(|| rust_8b07bcd2e19b0db4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B07BCD2E19B0DB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b07bcd2e19b0db4(regime);
                    bencher.iter(|| reference_8b07bcd2e19b0db4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E63CFC7255EB48D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e63cfc7255eb48d(regime);
                    bencher.iter(|| rust_8e63cfc7255eb48d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E63CFC7255EB48D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e63cfc7255eb48d(regime);
                    bencher.iter(|| reference_8e63cfc7255eb48d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_905865EE13ACF4FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_905865ee13acf4fe(regime);
                    bencher.iter(|| rust_905865ee13acf4fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_905865EE13ACF4FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_905865ee13acf4fe(regime);
                    bencher.iter(|| reference_905865ee13acf4fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9064D83B91BFD566.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9064d83b91bfd566(regime);
                    bencher.iter(|| rust_9064d83b91bfd566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9064D83B91BFD566.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9064d83b91bfd566(regime);
                    bencher.iter(|| reference_9064d83b91bfd566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94E670C49193C12E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94e670c49193c12e(regime);
                    bencher.iter(|| rust_94e670c49193c12e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94E670C49193C12E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94e670c49193c12e(regime);
                    bencher.iter(|| reference_94e670c49193c12e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_955883628A37A9A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_955883628a37a9a5(regime);
                    bencher.iter(|| rust_955883628a37a9a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_955883628A37A9A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_955883628a37a9a5(regime);
                    bencher.iter(|| reference_955883628a37a9a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B8929E427E85410.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b8929e427e85410(regime);
                    bencher.iter(|| rust_9b8929e427e85410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B8929E427E85410.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b8929e427e85410(regime);
                    bencher.iter(|| reference_9b8929e427e85410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0076E465EFB36F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0076e465efb36f8(regime);
                    bencher.iter(|| rust_a0076e465efb36f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0076E465EFB36F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0076e465efb36f8(regime);
                    bencher.iter(|| reference_a0076e465efb36f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A20ADD58CC55A8CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a20add58cc55a8ca(regime);
                    bencher.iter(|| rust_a20add58cc55a8ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A20ADD58CC55A8CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a20add58cc55a8ca(regime);
                    bencher.iter(|| reference_a20add58cc55a8ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A312803C61590B4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a312803c61590b4a(regime);
                    bencher.iter(|| rust_a312803c61590b4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A312803C61590B4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a312803c61590b4a(regime);
                    bencher.iter(|| reference_a312803c61590b4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4924D46A4726BA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4924d46a4726ba7(regime);
                    bencher.iter(|| rust_a4924d46a4726ba7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4924D46A4726BA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4924d46a4726ba7(regime);
                    bencher.iter(|| reference_a4924d46a4726ba7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAD9A1DE76074779.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aad9a1de76074779(regime);
                    bencher.iter(|| rust_aad9a1de76074779(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAD9A1DE76074779.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aad9a1de76074779(regime);
                    bencher.iter(|| reference_aad9a1de76074779(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD520B761A11141B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad520b761a11141b(regime);
                    bencher.iter(|| rust_ad520b761a11141b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD520B761A11141B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad520b761a11141b(regime);
                    bencher.iter(|| reference_ad520b761a11141b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0CD3916F138FB77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0cd3916f138fb77(regime);
                    bencher.iter(|| rust_b0cd3916f138fb77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0CD3916F138FB77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0cd3916f138fb77(regime);
                    bencher.iter(|| reference_b0cd3916f138fb77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B293BA3665FDEBED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b293ba3665fdebed(regime);
                    bencher.iter(|| rust_b293ba3665fdebed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B293BA3665FDEBED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b293ba3665fdebed(regime);
                    bencher.iter(|| reference_b293ba3665fdebed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B68CE186BFDF4F76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b68ce186bfdf4f76(regime);
                    bencher.iter(|| rust_b68ce186bfdf4f76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B68CE186BFDF4F76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b68ce186bfdf4f76(regime);
                    bencher.iter(|| reference_b68ce186bfdf4f76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B91CE8844769E0FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b91ce8844769e0fe(regime);
                    bencher.iter(|| rust_b91ce8844769e0fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B91CE8844769E0FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b91ce8844769e0fe(regime);
                    bencher.iter(|| reference_b91ce8844769e0fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B98188C5E3D98D5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b98188c5e3d98d5d(regime);
                    bencher.iter(|| rust_b98188c5e3d98d5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B98188C5E3D98D5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b98188c5e3d98d5d(regime);
                    bencher.iter(|| reference_b98188c5e3d98d5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE7EB592742928DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be7eb592742928dc(regime);
                    bencher.iter(|| rust_be7eb592742928dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE7EB592742928DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be7eb592742928dc(regime);
                    bencher.iter(|| reference_be7eb592742928dc(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_6F6350709F9C2773 , REFERENCE_6F6350709F9C2773 , RUST_70E513FFD075B992 , REFERENCE_70E513FFD075B992 , RUST_71E000EE2E1E30BE , REFERENCE_71E000EE2E1E30BE , RUST_72F6803BE34889E2 , REFERENCE_72F6803BE34889E2 , RUST_753C760EBEB1A2EC , REFERENCE_753C760EBEB1A2EC , RUST_7AF93AFE64B1BEB3 , REFERENCE_7AF93AFE64B1BEB3 , RUST_7B76430FA0A66EF4 , REFERENCE_7B76430FA0A66EF4 , RUST_7EA73E0B3B45E385 , REFERENCE_7EA73E0B3B45E385 , RUST_815EC0ECA62703BA , REFERENCE_815EC0ECA62703BA , RUST_8291B4E77D956221 , REFERENCE_8291B4E77D956221 , RUST_893A6EB13AEDAD57 , REFERENCE_893A6EB13AEDAD57 , RUST_8A32AA80EC4E6646 , REFERENCE_8A32AA80EC4E6646 , RUST_8AB9A053F476A68F , REFERENCE_8AB9A053F476A68F , RUST_8B07BCD2E19B0DB4 , REFERENCE_8B07BCD2E19B0DB4 , RUST_8E63CFC7255EB48D , REFERENCE_8E63CFC7255EB48D , RUST_905865EE13ACF4FE , REFERENCE_905865EE13ACF4FE , RUST_9064D83B91BFD566 , REFERENCE_9064D83B91BFD566 , RUST_94E670C49193C12E , REFERENCE_94E670C49193C12E , RUST_955883628A37A9A5 , REFERENCE_955883628A37A9A5 , RUST_9B8929E427E85410 , REFERENCE_9B8929E427E85410 , RUST_A0076E465EFB36F8 , REFERENCE_A0076E465EFB36F8 , RUST_A20ADD58CC55A8CA , REFERENCE_A20ADD58CC55A8CA , RUST_A312803C61590B4A , REFERENCE_A312803C61590B4A , RUST_A4924D46A4726BA7 , REFERENCE_A4924D46A4726BA7 , RUST_AAD9A1DE76074779 , REFERENCE_AAD9A1DE76074779 , RUST_AD520B761A11141B , REFERENCE_AD520B761A11141B , RUST_B0CD3916F138FB77 , REFERENCE_B0CD3916F138FB77 , RUST_B293BA3665FDEBED , REFERENCE_B293BA3665FDEBED , RUST_B68CE186BFDF4F76 , REFERENCE_B68CE186BFDF4F76 , RUST_B91CE8844769E0FE , REFERENCE_B91CE8844769E0FE , RUST_B98188C5E3D98D5D , REFERENCE_B98188C5E3D98D5D , RUST_BE7EB592742928DC , REFERENCE_BE7EB592742928DC] , } , } ,);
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
