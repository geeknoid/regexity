//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_class_unicode_001";
regexity::regex!(Native0, "\\\\([^0-9a-f])", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\\\([^0-9a-f])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "X-WAB-GENDER:(\\d)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "X-WAB-GENDER:(\\d)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "sys\\$([^\\(])", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "sys\\$([^\\(])", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "Error::subs::run_clauses[^\\n]", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "Error::subs::run_clauses[^\\n]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "<%[^\"]", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "<%[^\"]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "<% \\w", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "<% \\w", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\$Ticket->id\\s", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\$Ticket->id\\s", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "Error::subs::try[^\\n]", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "Error::subs::try[^\\n]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\x00\\x00\\x00[^\\x00]", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\x00\\x00\\x00[^\\x00]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "<\\?=[\\w\\s@$]", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "<\\?=[\\w\\s@$]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\$Transaction->id\\s", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\$Transaction->id\\s", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "CRC16_CCITT[^_]", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "CRC16_CCITT[^_]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "&\\s", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "&\\s", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "mysql_version_eq\\(\\s", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "mysql_version_eq\\(\\s", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, " cpassword=\\\"[^\\\"]", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, " cpassword=\\\"[^\\\"]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "<\\?=[^?]", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "<\\?=[^?]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "%PDF-1.\\d{1}", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "%PDF-1.\\d{1}", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\\\u00\\d\\d\\\\u00\\d\\d\\\\u00\\d\\d\\\\u00\\d\\d",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\\\u00\\d\\d\\\\u00\\d\\d\\\\u00\\d\\d\\\\u00\\d\\d",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "GET\\s\\/\\?(s|c)id=", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "GET\\s\\/\\?(s|c)id=", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "getParameter\\(\".\"\\)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "getParameter\\(\".\"\\)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, ";.Sk", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, ";.Sk", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    ">\\|\\|\\|%s\\|\\|\\|%s\\|\\|\\|\\d\\|\\|\\|%s\\|\\|\\|%s\\|\\|\\|%s\\|\\|\\|%s\\|\\|\\|<",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    ">\\|\\|\\|%s\\|\\|\\|%s\\|\\|\\|\\d\\|\\|\\|%s\\|\\|\\|%s\\|\\|\\|%s\\|\\|\\|%s\\|\\|\\|<",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\.replace\\(\\/\\w\\/g", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\.replace\\(\\/\\w\\/g", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\x00[^\\x00]\\x00[^\\x00]", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\x00[^\\x00]\\x00[^\\x00]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "@\\$_REQUEST\\[\\d\\]\\)\\.@\\$_\\(\\$_REQUEST\\[\\d\\]\\)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "@\\$_REQUEST\\[\\d\\]\\)\\.@\\$_\\(\\$_REQUEST\\[\\d\\]\\)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "HbbTV/1.1.1 \\(;;;;;\\) Maple_2011",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "HbbTV/1.1.1 \\(;;;;;\\) Maple_2011", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "@\\$_POST\\[\\d\\]\\)\\.@\\$_\\(\\$_POST\\[\\d\\]\\)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "@\\$_POST\\[\\d\\]\\)\\.@\\$_\\(\\$_POST\\[\\d\\]\\)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "e\\+.-v\\+.-a\\+.-l", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "e\\+.-v\\+.-a\\+.-l", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[^-+_.A-Za-z0-9]", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[^-+_.A-Za-z0-9]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[^\\x09\\x0a\\x0d\\x20-\\x7f]", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[^\\x09\\x0a\\x0d\\x20-\\x7f]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[^\\x{0001}-\\x{FFFF}]", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[^\\x{0001}-\\x{FFFF}]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[^a-zA-Z0-9_\\x7f-\\xff]", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[^a-zA-Z0-9_\\x7f-\\xff]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7488usize,
        id: "515dbd70ff9cfbda",
        pattern: "\\\\([^0-9a-f])",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 5267usize,
        id: "807aa0256198497b",
        pattern: "X-WAB-GENDER:(\\d)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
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
        index: 13791usize,
        id: "f7614a9b31ebef39",
        pattern: "sys\\$([^\\(])",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/vms/mms2make.pl",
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
        index: 4825usize,
        id: "0ffa444c851a3d14",
        pattern: "Error::subs::run_clauses[^\\n]",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Error.pm",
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
        index: 4232usize,
        id: "1247590a9b604156",
        pattern: "<%[^\"]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4226usize,
        id: "18dbefe8e5212473",
        pattern: "<% \\w",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6271usize,
        id: "482c9009207ca9c6",
        pattern: "\\$Ticket->id\\s",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Migrate/Incremental.pm",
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
        index: 4826usize,
        id: "50d0a6a77bd43d63",
        pattern: "Error::subs::try[^\\n]",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Error.pm",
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
        index: 8401usize,
        id: "51ef4f70c5bdda7b",
        pattern: "\\x00\\x00\\x00[^\\x00]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_charset.php",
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
        index: 4332usize,
        id: "922ed7c86ee829b1",
        pattern: "<\\?=[\\w\\s@$]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6272usize,
        id: "9a2ad0997161aa64",
        pattern: "\\$Transaction->id\\s",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Migrate/Incremental.pm",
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
        index: 4746usize,
        id: "a5ee0fbcdc98bc15",
        pattern: "CRC16_CCITT[^_]",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/MALW_TRITON_ICS_FRAMEWORK.yar",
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
        index: 449usize,
        id: "b3605117c5be7e24",
        pattern: "&\\s",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2018-5955/cve-2018-5955.rules",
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
        index: 13570usize,
        id: "b37dedf47e22ccbc",
        pattern: "mysql_version_eq\\(\\s",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/lts_autobump.pl",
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
        index: 225usize,
        id: "f04328b7517cf62c",
        pattern: " cpassword=\\\"[^\\\"]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_gpp_cpassword.yar",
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
        index: 4333usize,
        id: "f33b0b462621f168",
        pattern: "<\\?=[^?]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells_ext_vars.yar",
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
        index: 386usize,
        id: "d72c6b9eb0e28c01",
        pattern: "%PDF-1.\\d{1}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 7544usize,
        id: "a5bfaecb7c575d79",
        pattern: "\\\\u00\\d\\d\\\\u00\\d\\d\\\\u00\\d\\d\\\\u00\\d\\d",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4856usize,
        id: "0c804171c1fa116b",
        pattern: "GET\\s\\/\\?(s|c)id=",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_triton_mal_sshdoor.yar",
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
        index: 13311usize,
        id: "1994d1cb00819bbf",
        pattern: "getParameter\\(\".\"\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4191usize,
        id: "a4d02b448879f702",
        pattern: ";.Sk",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/deprecated/Android/Android_Metasploit.yar",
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
        index: 4515usize,
        id: "afe1374b1cad0bcf",
        pattern: ">\\|\\|\\|%s\\|\\|\\|%s\\|\\|\\|\\d\\|\\|\\|%s\\|\\|\\|%s\\|\\|\\|%s\\|\\|\\|%s\\|\\|\\|<",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_triton_mal_sshdoor.yar",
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
        index: 6765usize,
        id: "f0fde922436c79d1",
        pattern: "\\.replace\\(\\/\\w\\/g",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 8400usize,
        id: "11b0d650c57cc35d",
        pattern: "\\x00[^\\x00]\\x00[^\\x00]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_charset.php",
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
        index: 4553usize,
        id: "37933ccff97aca54",
        pattern: "@\\$_REQUEST\\[\\d\\]\\)\\.@\\$_\\(\\$_REQUEST\\[\\d\\]\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4882usize,
        id: "4818398eb300632b",
        pattern: "HbbTV/1.1.1 \\(;;;;;\\) Maple_2011",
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
        index: 4551usize,
        id: "ae17116bd544a226",
        pattern: "@\\$_POST\\[\\d\\]\\)\\.@\\$_\\(\\$_POST\\[\\d\\]\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 13223usize,
        id: "bad166fc48ea6237",
        pattern: "e\\+.-v\\+.-a\\+.-l",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 5871usize,
        id: "0773332312896170",
        pattern: "[^-+_.A-Za-z0-9]",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Framework/Cache/Adapter/FileCache.php",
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
        index: 6035usize,
        id: "10d4fa630b73af4b",
        pattern: "[^\\x09\\x0a\\x0d\\x20-\\x7f]",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/WebService/Server/XMLRPC.pm",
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
        index: 6043usize,
        id: "1242c891f9b0c17b",
        pattern: "[^\\x{0001}-\\x{FFFF}]",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Import/Import.php",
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
        index: 6100usize,
        id: "17915d7d7c04e3fc",
        pattern: "[^a-zA-Z0-9_\\x7f-\\xff]",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Plugins/Export/ExportPhparray.php",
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
    fn setup_rust_515dbd70ff9cfbda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_515DBD70FF9CFBDA,
        GROUP_NAME,
        "count_rust_0_9a_f_515dbd70ff9cfbda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_515dbd70ff9cfbda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_515dbd70ff9cfbda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_515dbd70ff9cfbda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_515dbd70ff9cfbda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_515dbd70ff9cfbda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_515dbd70ff9cfbda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_515dbd70ff9cfbda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_515dbd70ff9cfbda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_515dbd70ff9cfbda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_515dbd70ff9cfbda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_515dbd70ff9cfbda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_515dbd70ff9cfbda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_515dbd70ff9cfbda)]
    fn rust_515dbd70ff9cfbda(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_515dbd70ff9cfbda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_515dbd70ff9cfbda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_515DBD70FF9CFBDA,
        GROUP_NAME,
        "count_rust_0_9a_f_515dbd70ff9cfbda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_515dbd70ff9cfbda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_515dbd70ff9cfbda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_515dbd70ff9cfbda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_515dbd70ff9cfbda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_515dbd70ff9cfbda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_515dbd70ff9cfbda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_515dbd70ff9cfbda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_515dbd70ff9cfbda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_515dbd70ff9cfbda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_515dbd70ff9cfbda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_515dbd70ff9cfbda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_515dbd70ff9cfbda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_515dbd70ff9cfbda)]
    fn reference_515dbd70ff9cfbda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_515dbd70ff9cfbda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_807aa0256198497b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_807AA0256198497B,
        GROUP_NAME,
        "count_rust_x_wab_gender_d_807aa0256198497b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_807aa0256198497b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_807aa0256198497b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_807aa0256198497b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_807aa0256198497b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_807aa0256198497b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_807aa0256198497b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_807aa0256198497b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_807aa0256198497b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_807aa0256198497b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_807aa0256198497b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_807aa0256198497b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_807aa0256198497b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_807aa0256198497b)]
    fn rust_807aa0256198497b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_807aa0256198497b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_807aa0256198497b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_807AA0256198497B,
        GROUP_NAME,
        "count_rust_x_wab_gender_d_807aa0256198497b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_807aa0256198497b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_807aa0256198497b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_807aa0256198497b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_807aa0256198497b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_807aa0256198497b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_807aa0256198497b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_807aa0256198497b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_807aa0256198497b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_807aa0256198497b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_807aa0256198497b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_807aa0256198497b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_807aa0256198497b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_807aa0256198497b)]
    fn reference_807aa0256198497b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_807aa0256198497b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7614a9b31ebef39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F7614A9B31EBEF39, GROUP_NAME, "count_rust_sys_f7614a9b31ebef39")]
    #[bench::empty(args = (0usize), setup = setup_rust_f7614a9b31ebef39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7614a9b31ebef39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7614a9b31ebef39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7614a9b31ebef39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7614a9b31ebef39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7614a9b31ebef39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7614a9b31ebef39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7614a9b31ebef39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7614a9b31ebef39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7614a9b31ebef39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7614a9b31ebef39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7614a9b31ebef39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7614a9b31ebef39)]
    fn rust_f7614a9b31ebef39(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7614a9b31ebef39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7614a9b31ebef39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7614A9B31EBEF39,
        GROUP_NAME,
        "count_rust_sys_f7614a9b31ebef39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7614a9b31ebef39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7614a9b31ebef39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7614a9b31ebef39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7614a9b31ebef39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7614a9b31ebef39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7614a9b31ebef39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7614a9b31ebef39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7614a9b31ebef39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7614a9b31ebef39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7614a9b31ebef39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7614a9b31ebef39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7614a9b31ebef39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7614a9b31ebef39)]
    fn reference_f7614a9b31ebef39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7614a9b31ebef39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ffa444c851a3d14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FFA444C851A3D14,
        GROUP_NAME,
        "count_rust_error_subs_run_clauses_0ffa444c851a3d14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ffa444c851a3d14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ffa444c851a3d14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ffa444c851a3d14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ffa444c851a3d14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ffa444c851a3d14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ffa444c851a3d14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ffa444c851a3d14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ffa444c851a3d14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ffa444c851a3d14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ffa444c851a3d14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ffa444c851a3d14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ffa444c851a3d14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ffa444c851a3d14)]
    fn rust_0ffa444c851a3d14(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ffa444c851a3d14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ffa444c851a3d14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FFA444C851A3D14,
        GROUP_NAME,
        "count_rust_error_subs_run_clauses_0ffa444c851a3d14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ffa444c851a3d14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ffa444c851a3d14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ffa444c851a3d14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ffa444c851a3d14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ffa444c851a3d14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ffa444c851a3d14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ffa444c851a3d14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ffa444c851a3d14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ffa444c851a3d14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ffa444c851a3d14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ffa444c851a3d14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ffa444c851a3d14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ffa444c851a3d14)]
    fn reference_0ffa444c851a3d14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ffa444c851a3d14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1247590a9b604156(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1247590A9B604156,
        GROUP_NAME,
        "count_rust_pattern_1247590a9b604156"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1247590a9b604156)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1247590a9b604156)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1247590a9b604156)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1247590a9b604156)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1247590a9b604156)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1247590a9b604156)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1247590a9b604156)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1247590a9b604156)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1247590a9b604156)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1247590a9b604156)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1247590a9b604156)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1247590a9b604156)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1247590a9b604156)]
    fn rust_1247590a9b604156(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1247590a9b604156"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1247590a9b604156(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1247590A9B604156,
        GROUP_NAME,
        "count_rust_pattern_1247590a9b604156"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1247590a9b604156)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1247590a9b604156)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1247590a9b604156)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1247590a9b604156)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1247590a9b604156)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1247590a9b604156)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1247590a9b604156)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1247590a9b604156)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1247590a9b604156)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1247590a9b604156)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1247590a9b604156)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1247590a9b604156)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1247590a9b604156)]
    fn reference_1247590a9b604156(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1247590a9b604156"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18dbefe8e5212473(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_18DBEFE8E5212473, GROUP_NAME, "count_rust_w_18dbefe8e5212473")]
    #[bench::empty(args = (0usize), setup = setup_rust_18dbefe8e5212473)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18dbefe8e5212473)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18dbefe8e5212473)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18dbefe8e5212473)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18dbefe8e5212473)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18dbefe8e5212473)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18dbefe8e5212473)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18dbefe8e5212473)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18dbefe8e5212473)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18dbefe8e5212473)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18dbefe8e5212473)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18dbefe8e5212473)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18dbefe8e5212473)]
    fn rust_18dbefe8e5212473(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18dbefe8e5212473"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18dbefe8e5212473(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18DBEFE8E5212473,
        GROUP_NAME,
        "count_rust_w_18dbefe8e5212473"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18dbefe8e5212473)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18dbefe8e5212473)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18dbefe8e5212473)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18dbefe8e5212473)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18dbefe8e5212473)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18dbefe8e5212473)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18dbefe8e5212473)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18dbefe8e5212473)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18dbefe8e5212473)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18dbefe8e5212473)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18dbefe8e5212473)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18dbefe8e5212473)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18dbefe8e5212473)]
    fn reference_18dbefe8e5212473(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18dbefe8e5212473"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_482c9009207ca9c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_482C9009207CA9C6,
        GROUP_NAME,
        "count_rust_ticket_id_s_482c9009207ca9c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_482c9009207ca9c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_482c9009207ca9c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_482c9009207ca9c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_482c9009207ca9c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_482c9009207ca9c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_482c9009207ca9c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_482c9009207ca9c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_482c9009207ca9c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_482c9009207ca9c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_482c9009207ca9c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_482c9009207ca9c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_482c9009207ca9c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_482c9009207ca9c6)]
    fn rust_482c9009207ca9c6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_482c9009207ca9c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_482c9009207ca9c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_482C9009207CA9C6,
        GROUP_NAME,
        "count_rust_ticket_id_s_482c9009207ca9c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_482c9009207ca9c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_482c9009207ca9c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_482c9009207ca9c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_482c9009207ca9c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_482c9009207ca9c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_482c9009207ca9c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_482c9009207ca9c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_482c9009207ca9c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_482c9009207ca9c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_482c9009207ca9c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_482c9009207ca9c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_482c9009207ca9c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_482c9009207ca9c6)]
    fn reference_482c9009207ca9c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_482c9009207ca9c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50d0a6a77bd43d63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50D0A6A77BD43D63,
        GROUP_NAME,
        "count_rust_error_subs_try_n_50d0a6a77bd43d63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50d0a6a77bd43d63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50d0a6a77bd43d63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50d0a6a77bd43d63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50d0a6a77bd43d63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50d0a6a77bd43d63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50d0a6a77bd43d63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50d0a6a77bd43d63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50d0a6a77bd43d63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50d0a6a77bd43d63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50d0a6a77bd43d63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50d0a6a77bd43d63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50d0a6a77bd43d63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50d0a6a77bd43d63)]
    fn rust_50d0a6a77bd43d63(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50d0a6a77bd43d63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50d0a6a77bd43d63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50D0A6A77BD43D63,
        GROUP_NAME,
        "count_rust_error_subs_try_n_50d0a6a77bd43d63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50d0a6a77bd43d63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50d0a6a77bd43d63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50d0a6a77bd43d63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50d0a6a77bd43d63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50d0a6a77bd43d63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50d0a6a77bd43d63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50d0a6a77bd43d63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50d0a6a77bd43d63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50d0a6a77bd43d63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50d0a6a77bd43d63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50d0a6a77bd43d63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50d0a6a77bd43d63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50d0a6a77bd43d63)]
    fn reference_50d0a6a77bd43d63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50d0a6a77bd43d63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51ef4f70c5bdda7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51EF4F70C5BDDA7B,
        GROUP_NAME,
        "count_rust_x00_x00_x00_x00_51ef4f70c5bdda7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51ef4f70c5bdda7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51ef4f70c5bdda7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51ef4f70c5bdda7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51ef4f70c5bdda7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51ef4f70c5bdda7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51ef4f70c5bdda7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51ef4f70c5bdda7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51ef4f70c5bdda7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51ef4f70c5bdda7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51ef4f70c5bdda7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51ef4f70c5bdda7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51ef4f70c5bdda7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51ef4f70c5bdda7b)]
    fn rust_51ef4f70c5bdda7b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51ef4f70c5bdda7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51ef4f70c5bdda7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51EF4F70C5BDDA7B,
        GROUP_NAME,
        "count_rust_x00_x00_x00_x00_51ef4f70c5bdda7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51ef4f70c5bdda7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51ef4f70c5bdda7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51ef4f70c5bdda7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51ef4f70c5bdda7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51ef4f70c5bdda7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51ef4f70c5bdda7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51ef4f70c5bdda7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51ef4f70c5bdda7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51ef4f70c5bdda7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51ef4f70c5bdda7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51ef4f70c5bdda7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51ef4f70c5bdda7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51ef4f70c5bdda7b)]
    fn reference_51ef4f70c5bdda7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51ef4f70c5bdda7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_922ed7c86ee829b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_922ED7C86EE829B1, GROUP_NAME, "count_rust_w_s_922ed7c86ee829b1")]
    #[bench::empty(args = (0usize), setup = setup_rust_922ed7c86ee829b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_922ed7c86ee829b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_922ed7c86ee829b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_922ed7c86ee829b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_922ed7c86ee829b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_922ed7c86ee829b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_922ed7c86ee829b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_922ed7c86ee829b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_922ed7c86ee829b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_922ed7c86ee829b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_922ed7c86ee829b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_922ed7c86ee829b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_922ed7c86ee829b1)]
    fn rust_922ed7c86ee829b1(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_922ed7c86ee829b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_922ed7c86ee829b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_922ED7C86EE829B1,
        GROUP_NAME,
        "count_rust_w_s_922ed7c86ee829b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_922ed7c86ee829b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_922ed7c86ee829b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_922ed7c86ee829b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_922ed7c86ee829b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_922ed7c86ee829b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_922ed7c86ee829b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_922ed7c86ee829b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_922ed7c86ee829b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_922ed7c86ee829b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_922ed7c86ee829b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_922ed7c86ee829b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_922ed7c86ee829b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_922ed7c86ee829b1)]
    fn reference_922ed7c86ee829b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_922ed7c86ee829b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a2ad0997161aa64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A2AD0997161AA64,
        GROUP_NAME,
        "count_rust_transaction_id_s_9a2ad0997161aa64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a2ad0997161aa64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a2ad0997161aa64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a2ad0997161aa64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a2ad0997161aa64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a2ad0997161aa64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a2ad0997161aa64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a2ad0997161aa64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a2ad0997161aa64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a2ad0997161aa64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a2ad0997161aa64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a2ad0997161aa64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a2ad0997161aa64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a2ad0997161aa64)]
    fn rust_9a2ad0997161aa64(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a2ad0997161aa64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a2ad0997161aa64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A2AD0997161AA64,
        GROUP_NAME,
        "count_rust_transaction_id_s_9a2ad0997161aa64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a2ad0997161aa64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a2ad0997161aa64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a2ad0997161aa64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a2ad0997161aa64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a2ad0997161aa64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a2ad0997161aa64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a2ad0997161aa64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a2ad0997161aa64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a2ad0997161aa64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a2ad0997161aa64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a2ad0997161aa64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a2ad0997161aa64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a2ad0997161aa64)]
    fn reference_9a2ad0997161aa64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a2ad0997161aa64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5ee0fbcdc98bc15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5EE0FBCDC98BC15,
        GROUP_NAME,
        "count_rust_crc16_ccitt_a5ee0fbcdc98bc15"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5ee0fbcdc98bc15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5ee0fbcdc98bc15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5ee0fbcdc98bc15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5ee0fbcdc98bc15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5ee0fbcdc98bc15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5ee0fbcdc98bc15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5ee0fbcdc98bc15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5ee0fbcdc98bc15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5ee0fbcdc98bc15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5ee0fbcdc98bc15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5ee0fbcdc98bc15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5ee0fbcdc98bc15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5ee0fbcdc98bc15)]
    fn rust_a5ee0fbcdc98bc15(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5ee0fbcdc98bc15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5ee0fbcdc98bc15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5EE0FBCDC98BC15,
        GROUP_NAME,
        "count_rust_crc16_ccitt_a5ee0fbcdc98bc15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5ee0fbcdc98bc15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5ee0fbcdc98bc15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5ee0fbcdc98bc15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5ee0fbcdc98bc15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5ee0fbcdc98bc15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5ee0fbcdc98bc15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5ee0fbcdc98bc15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5ee0fbcdc98bc15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5ee0fbcdc98bc15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5ee0fbcdc98bc15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5ee0fbcdc98bc15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5ee0fbcdc98bc15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5ee0fbcdc98bc15)]
    fn reference_a5ee0fbcdc98bc15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5ee0fbcdc98bc15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3605117c5be7e24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B3605117C5BE7E24, GROUP_NAME, "count_rust_s_b3605117c5be7e24")]
    #[bench::empty(args = (0usize), setup = setup_rust_b3605117c5be7e24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3605117c5be7e24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3605117c5be7e24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3605117c5be7e24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3605117c5be7e24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3605117c5be7e24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3605117c5be7e24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3605117c5be7e24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3605117c5be7e24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3605117c5be7e24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3605117c5be7e24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3605117c5be7e24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3605117c5be7e24)]
    fn rust_b3605117c5be7e24(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3605117c5be7e24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3605117c5be7e24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3605117C5BE7E24,
        GROUP_NAME,
        "count_rust_s_b3605117c5be7e24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3605117c5be7e24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3605117c5be7e24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3605117c5be7e24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3605117c5be7e24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3605117c5be7e24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3605117c5be7e24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3605117c5be7e24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3605117c5be7e24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3605117c5be7e24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3605117c5be7e24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3605117c5be7e24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3605117c5be7e24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3605117c5be7e24)]
    fn reference_b3605117c5be7e24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3605117c5be7e24"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b37dedf47e22ccbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B37DEDF47E22CCBC,
        GROUP_NAME,
        "count_rust_mysql_version_eq_s_b37dedf47e22ccbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b37dedf47e22ccbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b37dedf47e22ccbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b37dedf47e22ccbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b37dedf47e22ccbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b37dedf47e22ccbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b37dedf47e22ccbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b37dedf47e22ccbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b37dedf47e22ccbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b37dedf47e22ccbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b37dedf47e22ccbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b37dedf47e22ccbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b37dedf47e22ccbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b37dedf47e22ccbc)]
    fn rust_b37dedf47e22ccbc(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b37dedf47e22ccbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b37dedf47e22ccbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B37DEDF47E22CCBC,
        GROUP_NAME,
        "count_rust_mysql_version_eq_s_b37dedf47e22ccbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b37dedf47e22ccbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b37dedf47e22ccbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b37dedf47e22ccbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b37dedf47e22ccbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b37dedf47e22ccbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b37dedf47e22ccbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b37dedf47e22ccbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b37dedf47e22ccbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b37dedf47e22ccbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b37dedf47e22ccbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b37dedf47e22ccbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b37dedf47e22ccbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b37dedf47e22ccbc)]
    fn reference_b37dedf47e22ccbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b37dedf47e22ccbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f04328b7517cf62c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F04328B7517CF62C,
        GROUP_NAME,
        "count_rust_cpassword_f04328b7517cf62c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f04328b7517cf62c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f04328b7517cf62c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f04328b7517cf62c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f04328b7517cf62c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f04328b7517cf62c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f04328b7517cf62c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f04328b7517cf62c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f04328b7517cf62c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f04328b7517cf62c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f04328b7517cf62c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f04328b7517cf62c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f04328b7517cf62c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f04328b7517cf62c)]
    fn rust_f04328b7517cf62c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f04328b7517cf62c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f04328b7517cf62c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F04328B7517CF62C,
        GROUP_NAME,
        "count_rust_cpassword_f04328b7517cf62c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f04328b7517cf62c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f04328b7517cf62c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f04328b7517cf62c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f04328b7517cf62c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f04328b7517cf62c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f04328b7517cf62c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f04328b7517cf62c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f04328b7517cf62c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f04328b7517cf62c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f04328b7517cf62c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f04328b7517cf62c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f04328b7517cf62c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f04328b7517cf62c)]
    fn reference_f04328b7517cf62c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f04328b7517cf62c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f33b0b462621f168(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F33B0B462621F168,
        GROUP_NAME,
        "count_rust_pattern_f33b0b462621f168"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f33b0b462621f168)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f33b0b462621f168)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f33b0b462621f168)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f33b0b462621f168)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f33b0b462621f168)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f33b0b462621f168)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f33b0b462621f168)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f33b0b462621f168)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f33b0b462621f168)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f33b0b462621f168)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f33b0b462621f168)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f33b0b462621f168)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f33b0b462621f168)]
    fn rust_f33b0b462621f168(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f33b0b462621f168"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f33b0b462621f168(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F33B0B462621F168,
        GROUP_NAME,
        "count_rust_pattern_f33b0b462621f168"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f33b0b462621f168)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f33b0b462621f168)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f33b0b462621f168)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f33b0b462621f168)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f33b0b462621f168)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f33b0b462621f168)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f33b0b462621f168)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f33b0b462621f168)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f33b0b462621f168)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f33b0b462621f168)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f33b0b462621f168)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f33b0b462621f168)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f33b0b462621f168)]
    fn reference_f33b0b462621f168(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f33b0b462621f168"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d72c6b9eb0e28c01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D72C6B9EB0E28C01,
        GROUP_NAME,
        "count_rust_pdf_1_d_1_d72c6b9eb0e28c01"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d72c6b9eb0e28c01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d72c6b9eb0e28c01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d72c6b9eb0e28c01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d72c6b9eb0e28c01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d72c6b9eb0e28c01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d72c6b9eb0e28c01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d72c6b9eb0e28c01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d72c6b9eb0e28c01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d72c6b9eb0e28c01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d72c6b9eb0e28c01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d72c6b9eb0e28c01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d72c6b9eb0e28c01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d72c6b9eb0e28c01)]
    fn rust_d72c6b9eb0e28c01(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d72c6b9eb0e28c01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d72c6b9eb0e28c01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D72C6B9EB0E28C01,
        GROUP_NAME,
        "count_rust_pdf_1_d_1_d72c6b9eb0e28c01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d72c6b9eb0e28c01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d72c6b9eb0e28c01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d72c6b9eb0e28c01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d72c6b9eb0e28c01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d72c6b9eb0e28c01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d72c6b9eb0e28c01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d72c6b9eb0e28c01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d72c6b9eb0e28c01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d72c6b9eb0e28c01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d72c6b9eb0e28c01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d72c6b9eb0e28c01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d72c6b9eb0e28c01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d72c6b9eb0e28c01)]
    fn reference_d72c6b9eb0e28c01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d72c6b9eb0e28c01"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5bfaecb7c575d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5BFAECB7C575D79,
        GROUP_NAME,
        "count_rust_u00_d_d_u00_a5bfaecb7c575d79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5bfaecb7c575d79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5bfaecb7c575d79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5bfaecb7c575d79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5bfaecb7c575d79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5bfaecb7c575d79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5bfaecb7c575d79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5bfaecb7c575d79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5bfaecb7c575d79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5bfaecb7c575d79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5bfaecb7c575d79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5bfaecb7c575d79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5bfaecb7c575d79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5bfaecb7c575d79)]
    fn rust_a5bfaecb7c575d79(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5bfaecb7c575d79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5bfaecb7c575d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5BFAECB7C575D79,
        GROUP_NAME,
        "count_rust_u00_d_d_u00_a5bfaecb7c575d79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5bfaecb7c575d79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5bfaecb7c575d79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5bfaecb7c575d79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5bfaecb7c575d79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5bfaecb7c575d79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5bfaecb7c575d79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5bfaecb7c575d79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5bfaecb7c575d79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5bfaecb7c575d79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5bfaecb7c575d79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5bfaecb7c575d79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5bfaecb7c575d79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5bfaecb7c575d79)]
    fn reference_a5bfaecb7c575d79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5bfaecb7c575d79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c804171c1fa116b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C804171C1FA116B,
        GROUP_NAME,
        "count_rust_get_s_s_c_0c804171c1fa116b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c804171c1fa116b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c804171c1fa116b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c804171c1fa116b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c804171c1fa116b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c804171c1fa116b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c804171c1fa116b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c804171c1fa116b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c804171c1fa116b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c804171c1fa116b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c804171c1fa116b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c804171c1fa116b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c804171c1fa116b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c804171c1fa116b)]
    fn rust_0c804171c1fa116b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c804171c1fa116b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c804171c1fa116b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C804171C1FA116B,
        GROUP_NAME,
        "count_rust_get_s_s_c_0c804171c1fa116b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c804171c1fa116b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c804171c1fa116b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c804171c1fa116b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c804171c1fa116b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c804171c1fa116b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c804171c1fa116b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c804171c1fa116b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c804171c1fa116b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c804171c1fa116b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c804171c1fa116b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c804171c1fa116b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c804171c1fa116b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c804171c1fa116b)]
    fn reference_0c804171c1fa116b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c804171c1fa116b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1994d1cb00819bbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1994D1CB00819BBF,
        GROUP_NAME,
        "count_rust_getparameter_1994d1cb00819bbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1994d1cb00819bbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1994d1cb00819bbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1994d1cb00819bbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1994d1cb00819bbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1994d1cb00819bbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1994d1cb00819bbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1994d1cb00819bbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1994d1cb00819bbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1994d1cb00819bbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1994d1cb00819bbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1994d1cb00819bbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1994d1cb00819bbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1994d1cb00819bbf)]
    fn rust_1994d1cb00819bbf(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1994d1cb00819bbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1994d1cb00819bbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1994D1CB00819BBF,
        GROUP_NAME,
        "count_rust_getparameter_1994d1cb00819bbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1994d1cb00819bbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1994d1cb00819bbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1994d1cb00819bbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1994d1cb00819bbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1994d1cb00819bbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1994d1cb00819bbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1994d1cb00819bbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1994d1cb00819bbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1994d1cb00819bbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1994d1cb00819bbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1994d1cb00819bbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1994d1cb00819bbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1994d1cb00819bbf)]
    fn reference_1994d1cb00819bbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1994d1cb00819bbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4d02b448879f702(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A4D02B448879F702, GROUP_NAME, "count_rust_sk_a4d02b448879f702")]
    #[bench::empty(args = (0usize), setup = setup_rust_a4d02b448879f702)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4d02b448879f702)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4d02b448879f702)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4d02b448879f702)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4d02b448879f702)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4d02b448879f702)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4d02b448879f702)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4d02b448879f702)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4d02b448879f702)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4d02b448879f702)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4d02b448879f702)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4d02b448879f702)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4d02b448879f702)]
    fn rust_a4d02b448879f702(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4d02b448879f702"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4d02b448879f702(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4D02B448879F702,
        GROUP_NAME,
        "count_rust_sk_a4d02b448879f702"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4d02b448879f702)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4d02b448879f702)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4d02b448879f702)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4d02b448879f702)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4d02b448879f702)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4d02b448879f702)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4d02b448879f702)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4d02b448879f702)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4d02b448879f702)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4d02b448879f702)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4d02b448879f702)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4d02b448879f702)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4d02b448879f702)]
    fn reference_a4d02b448879f702(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4d02b448879f702"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afe1374b1cad0bcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFE1374B1CAD0BCF,
        GROUP_NAME,
        "count_rust_s_s_d_s_afe1374b1cad0bcf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afe1374b1cad0bcf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afe1374b1cad0bcf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afe1374b1cad0bcf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afe1374b1cad0bcf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afe1374b1cad0bcf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afe1374b1cad0bcf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afe1374b1cad0bcf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afe1374b1cad0bcf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afe1374b1cad0bcf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afe1374b1cad0bcf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afe1374b1cad0bcf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afe1374b1cad0bcf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afe1374b1cad0bcf)]
    fn rust_afe1374b1cad0bcf(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afe1374b1cad0bcf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afe1374b1cad0bcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFE1374B1CAD0BCF,
        GROUP_NAME,
        "count_rust_s_s_d_s_afe1374b1cad0bcf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afe1374b1cad0bcf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afe1374b1cad0bcf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afe1374b1cad0bcf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afe1374b1cad0bcf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afe1374b1cad0bcf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afe1374b1cad0bcf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afe1374b1cad0bcf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afe1374b1cad0bcf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afe1374b1cad0bcf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afe1374b1cad0bcf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afe1374b1cad0bcf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afe1374b1cad0bcf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afe1374b1cad0bcf)]
    fn reference_afe1374b1cad0bcf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afe1374b1cad0bcf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0fde922436c79d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0FDE922436C79D1,
        GROUP_NAME,
        "count_rust_replace_w_g_f0fde922436c79d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0fde922436c79d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0fde922436c79d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0fde922436c79d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0fde922436c79d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0fde922436c79d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0fde922436c79d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0fde922436c79d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0fde922436c79d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0fde922436c79d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0fde922436c79d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0fde922436c79d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0fde922436c79d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0fde922436c79d1)]
    fn rust_f0fde922436c79d1(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0fde922436c79d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0fde922436c79d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0FDE922436C79D1,
        GROUP_NAME,
        "count_rust_replace_w_g_f0fde922436c79d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0fde922436c79d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0fde922436c79d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0fde922436c79d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0fde922436c79d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0fde922436c79d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0fde922436c79d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0fde922436c79d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0fde922436c79d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0fde922436c79d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0fde922436c79d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0fde922436c79d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0fde922436c79d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0fde922436c79d1)]
    fn reference_f0fde922436c79d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0fde922436c79d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11b0d650c57cc35d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11B0D650C57CC35D,
        GROUP_NAME,
        "count_rust_x00_x00_x00_x00_11b0d650c57cc35d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11b0d650c57cc35d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11b0d650c57cc35d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11b0d650c57cc35d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11b0d650c57cc35d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11b0d650c57cc35d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11b0d650c57cc35d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11b0d650c57cc35d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11b0d650c57cc35d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11b0d650c57cc35d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11b0d650c57cc35d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11b0d650c57cc35d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11b0d650c57cc35d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11b0d650c57cc35d)]
    fn rust_11b0d650c57cc35d(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11b0d650c57cc35d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11b0d650c57cc35d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11B0D650C57CC35D,
        GROUP_NAME,
        "count_rust_x00_x00_x00_x00_11b0d650c57cc35d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11b0d650c57cc35d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11b0d650c57cc35d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11b0d650c57cc35d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11b0d650c57cc35d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11b0d650c57cc35d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11b0d650c57cc35d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11b0d650c57cc35d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11b0d650c57cc35d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11b0d650c57cc35d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11b0d650c57cc35d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11b0d650c57cc35d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11b0d650c57cc35d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11b0d650c57cc35d)]
    fn reference_11b0d650c57cc35d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11b0d650c57cc35d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37933ccff97aca54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37933CCFF97ACA54,
        GROUP_NAME,
        "count_rust_request_d_request_d_37933ccff97aca54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37933ccff97aca54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37933ccff97aca54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37933ccff97aca54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37933ccff97aca54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37933ccff97aca54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37933ccff97aca54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37933ccff97aca54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37933ccff97aca54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37933ccff97aca54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37933ccff97aca54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37933ccff97aca54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37933ccff97aca54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37933ccff97aca54)]
    fn rust_37933ccff97aca54(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37933ccff97aca54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37933ccff97aca54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37933CCFF97ACA54,
        GROUP_NAME,
        "count_rust_request_d_request_d_37933ccff97aca54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37933ccff97aca54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37933ccff97aca54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37933ccff97aca54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37933ccff97aca54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37933ccff97aca54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37933ccff97aca54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37933ccff97aca54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37933ccff97aca54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37933ccff97aca54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37933ccff97aca54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37933ccff97aca54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37933ccff97aca54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37933ccff97aca54)]
    fn reference_37933ccff97aca54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37933ccff97aca54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4818398eb300632b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4818398EB300632B,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_4818398eb300632b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4818398eb300632b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4818398eb300632b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4818398eb300632b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4818398eb300632b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4818398eb300632b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4818398eb300632b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4818398eb300632b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4818398eb300632b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4818398eb300632b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4818398eb300632b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4818398eb300632b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4818398eb300632b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4818398eb300632b)]
    fn rust_4818398eb300632b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4818398eb300632b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4818398eb300632b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4818398EB300632B,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_4818398eb300632b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4818398eb300632b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4818398eb300632b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4818398eb300632b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4818398eb300632b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4818398eb300632b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4818398eb300632b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4818398eb300632b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4818398eb300632b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4818398eb300632b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4818398eb300632b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4818398eb300632b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4818398eb300632b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4818398eb300632b)]
    fn reference_4818398eb300632b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4818398eb300632b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae17116bd544a226(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE17116BD544A226,
        GROUP_NAME,
        "count_rust_post_d_post_d_ae17116bd544a226"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae17116bd544a226)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae17116bd544a226)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae17116bd544a226)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae17116bd544a226)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae17116bd544a226)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae17116bd544a226)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae17116bd544a226)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae17116bd544a226)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae17116bd544a226)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae17116bd544a226)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae17116bd544a226)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae17116bd544a226)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae17116bd544a226)]
    fn rust_ae17116bd544a226(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae17116bd544a226"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae17116bd544a226(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE17116BD544A226,
        GROUP_NAME,
        "count_rust_post_d_post_d_ae17116bd544a226"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae17116bd544a226)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae17116bd544a226)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae17116bd544a226)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae17116bd544a226)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae17116bd544a226)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae17116bd544a226)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae17116bd544a226)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae17116bd544a226)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae17116bd544a226)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae17116bd544a226)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae17116bd544a226)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae17116bd544a226)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae17116bd544a226)]
    fn reference_ae17116bd544a226(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae17116bd544a226"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bad166fc48ea6237(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BAD166FC48EA6237,
        GROUP_NAME,
        "count_rust_e_v_a_l_bad166fc48ea6237"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bad166fc48ea6237)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bad166fc48ea6237)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bad166fc48ea6237)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bad166fc48ea6237)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bad166fc48ea6237)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bad166fc48ea6237)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bad166fc48ea6237)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bad166fc48ea6237)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bad166fc48ea6237)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bad166fc48ea6237)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bad166fc48ea6237)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bad166fc48ea6237)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bad166fc48ea6237)]
    fn rust_bad166fc48ea6237(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bad166fc48ea6237"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bad166fc48ea6237(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAD166FC48EA6237,
        GROUP_NAME,
        "count_rust_e_v_a_l_bad166fc48ea6237"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bad166fc48ea6237)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bad166fc48ea6237)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bad166fc48ea6237)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bad166fc48ea6237)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bad166fc48ea6237)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bad166fc48ea6237)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bad166fc48ea6237)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bad166fc48ea6237)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bad166fc48ea6237)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bad166fc48ea6237)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bad166fc48ea6237)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bad166fc48ea6237)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bad166fc48ea6237)]
    fn reference_bad166fc48ea6237(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bad166fc48ea6237"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0773332312896170(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0773332312896170,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0773332312896170"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0773332312896170)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0773332312896170)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0773332312896170)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0773332312896170)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0773332312896170)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0773332312896170)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0773332312896170)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0773332312896170)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0773332312896170)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0773332312896170)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0773332312896170)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0773332312896170)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0773332312896170)]
    fn rust_0773332312896170(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0773332312896170"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0773332312896170(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0773332312896170,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0773332312896170"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0773332312896170)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0773332312896170)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0773332312896170)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0773332312896170)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0773332312896170)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0773332312896170)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0773332312896170)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0773332312896170)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0773332312896170)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0773332312896170)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0773332312896170)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0773332312896170)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0773332312896170)]
    fn reference_0773332312896170(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0773332312896170"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10d4fa630b73af4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10D4FA630B73AF4B,
        GROUP_NAME,
        "count_rust_x09_x0a_x0d_x20_10d4fa630b73af4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10d4fa630b73af4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10d4fa630b73af4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10d4fa630b73af4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10d4fa630b73af4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10d4fa630b73af4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10d4fa630b73af4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10d4fa630b73af4b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10d4fa630b73af4b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10d4fa630b73af4b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10d4fa630b73af4b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10d4fa630b73af4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10d4fa630b73af4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10d4fa630b73af4b)]
    fn rust_10d4fa630b73af4b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10d4fa630b73af4b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10d4fa630b73af4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10D4FA630B73AF4B,
        GROUP_NAME,
        "count_rust_x09_x0a_x0d_x20_10d4fa630b73af4b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10d4fa630b73af4b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10d4fa630b73af4b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10d4fa630b73af4b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10d4fa630b73af4b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10d4fa630b73af4b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10d4fa630b73af4b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10d4fa630b73af4b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10d4fa630b73af4b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10d4fa630b73af4b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10d4fa630b73af4b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10d4fa630b73af4b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10d4fa630b73af4b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10d4fa630b73af4b)]
    fn reference_10d4fa630b73af4b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10d4fa630b73af4b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1242c891f9b0c17b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1242C891F9B0C17B,
        GROUP_NAME,
        "count_pcre_x_0001_x_ffff_1242c891f9b0c17b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1242c891f9b0c17b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1242c891f9b0c17b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1242c891f9b0c17b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1242c891f9b0c17b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1242c891f9b0c17b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1242c891f9b0c17b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1242c891f9b0c17b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1242c891f9b0c17b)]
    #[bench::space_run(args = (8usize), setup = setup_native_1242c891f9b0c17b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1242c891f9b0c17b)]
    #[bench::alternating(args = (10usize), setup = setup_native_1242c891f9b0c17b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1242c891f9b0c17b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1242c891f9b0c17b)]
    fn native_1242c891f9b0c17b(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1242c891f9b0c17b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1242c891f9b0c17b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1242C891F9B0C17B,
        GROUP_NAME,
        "count_rust_x_0001_x_ffff_1242c891f9b0c17b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1242c891f9b0c17b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1242c891f9b0c17b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1242c891f9b0c17b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1242c891f9b0c17b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1242c891f9b0c17b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1242c891f9b0c17b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1242c891f9b0c17b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1242c891f9b0c17b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1242c891f9b0c17b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1242c891f9b0c17b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1242c891f9b0c17b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1242c891f9b0c17b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1242c891f9b0c17b)]
    fn rust_1242c891f9b0c17b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1242c891f9b0c17b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1242c891f9b0c17b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1242C891F9B0C17B,
        GROUP_NAME,
        "count_rust_x_0001_x_ffff_1242c891f9b0c17b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1242c891f9b0c17b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1242c891f9b0c17b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1242c891f9b0c17b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1242c891f9b0c17b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1242c891f9b0c17b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1242c891f9b0c17b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1242c891f9b0c17b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1242c891f9b0c17b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1242c891f9b0c17b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1242c891f9b0c17b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1242c891f9b0c17b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1242c891f9b0c17b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1242c891f9b0c17b)]
    fn reference_1242c891f9b0c17b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1242c891f9b0c17b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17915d7d7c04e3fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17915D7D7C04E3FC,
        GROUP_NAME,
        "count_rust_a_za_z0_9_17915d7d7c04e3fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17915d7d7c04e3fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17915d7d7c04e3fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17915d7d7c04e3fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17915d7d7c04e3fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17915d7d7c04e3fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17915d7d7c04e3fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17915d7d7c04e3fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17915d7d7c04e3fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17915d7d7c04e3fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17915d7d7c04e3fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17915d7d7c04e3fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17915d7d7c04e3fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17915d7d7c04e3fc)]
    fn rust_17915d7d7c04e3fc(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17915d7d7c04e3fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17915d7d7c04e3fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17915D7D7C04E3FC,
        GROUP_NAME,
        "count_rust_a_za_z0_9_17915d7d7c04e3fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17915d7d7c04e3fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17915d7d7c04e3fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17915d7d7c04e3fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17915d7d7c04e3fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17915d7d7c04e3fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17915d7d7c04e3fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17915d7d7c04e3fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17915d7d7c04e3fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17915d7d7c04e3fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17915d7d7c04e3fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17915d7d7c04e3fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17915d7d7c04e3fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17915d7d7c04e3fc)]
    fn reference_17915d7d7c04e3fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17915d7d7c04e3fc"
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
                criterion::BenchmarkId::new(RUST_515DBD70FF9CFBDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_515dbd70ff9cfbda(regime);
                    bencher.iter(|| rust_515dbd70ff9cfbda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_515DBD70FF9CFBDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_515dbd70ff9cfbda(regime);
                    bencher.iter(|| reference_515dbd70ff9cfbda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_807AA0256198497B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_807aa0256198497b(regime);
                    bencher.iter(|| rust_807aa0256198497b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_807AA0256198497B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_807aa0256198497b(regime);
                    bencher.iter(|| reference_807aa0256198497b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7614A9B31EBEF39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7614a9b31ebef39(regime);
                    bencher.iter(|| rust_f7614a9b31ebef39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7614A9B31EBEF39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7614a9b31ebef39(regime);
                    bencher.iter(|| reference_f7614a9b31ebef39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FFA444C851A3D14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ffa444c851a3d14(regime);
                    bencher.iter(|| rust_0ffa444c851a3d14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FFA444C851A3D14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ffa444c851a3d14(regime);
                    bencher.iter(|| reference_0ffa444c851a3d14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1247590A9B604156.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1247590a9b604156(regime);
                    bencher.iter(|| rust_1247590a9b604156(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1247590A9B604156.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1247590a9b604156(regime);
                    bencher.iter(|| reference_1247590a9b604156(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18DBEFE8E5212473.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18dbefe8e5212473(regime);
                    bencher.iter(|| rust_18dbefe8e5212473(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18DBEFE8E5212473.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18dbefe8e5212473(regime);
                    bencher.iter(|| reference_18dbefe8e5212473(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_482C9009207CA9C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_482c9009207ca9c6(regime);
                    bencher.iter(|| rust_482c9009207ca9c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_482C9009207CA9C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_482c9009207ca9c6(regime);
                    bencher.iter(|| reference_482c9009207ca9c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50D0A6A77BD43D63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50d0a6a77bd43d63(regime);
                    bencher.iter(|| rust_50d0a6a77bd43d63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50D0A6A77BD43D63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50d0a6a77bd43d63(regime);
                    bencher.iter(|| reference_50d0a6a77bd43d63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51EF4F70C5BDDA7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51ef4f70c5bdda7b(regime);
                    bencher.iter(|| rust_51ef4f70c5bdda7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51EF4F70C5BDDA7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51ef4f70c5bdda7b(regime);
                    bencher.iter(|| reference_51ef4f70c5bdda7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_922ED7C86EE829B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_922ed7c86ee829b1(regime);
                    bencher.iter(|| rust_922ed7c86ee829b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_922ED7C86EE829B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_922ed7c86ee829b1(regime);
                    bencher.iter(|| reference_922ed7c86ee829b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A2AD0997161AA64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a2ad0997161aa64(regime);
                    bencher.iter(|| rust_9a2ad0997161aa64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A2AD0997161AA64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a2ad0997161aa64(regime);
                    bencher.iter(|| reference_9a2ad0997161aa64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5EE0FBCDC98BC15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5ee0fbcdc98bc15(regime);
                    bencher.iter(|| rust_a5ee0fbcdc98bc15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5EE0FBCDC98BC15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5ee0fbcdc98bc15(regime);
                    bencher.iter(|| reference_a5ee0fbcdc98bc15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3605117C5BE7E24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3605117c5be7e24(regime);
                    bencher.iter(|| rust_b3605117c5be7e24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3605117C5BE7E24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3605117c5be7e24(regime);
                    bencher.iter(|| reference_b3605117c5be7e24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B37DEDF47E22CCBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b37dedf47e22ccbc(regime);
                    bencher.iter(|| rust_b37dedf47e22ccbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B37DEDF47E22CCBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b37dedf47e22ccbc(regime);
                    bencher.iter(|| reference_b37dedf47e22ccbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F04328B7517CF62C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f04328b7517cf62c(regime);
                    bencher.iter(|| rust_f04328b7517cf62c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F04328B7517CF62C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f04328b7517cf62c(regime);
                    bencher.iter(|| reference_f04328b7517cf62c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F33B0B462621F168.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f33b0b462621f168(regime);
                    bencher.iter(|| rust_f33b0b462621f168(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F33B0B462621F168.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f33b0b462621f168(regime);
                    bencher.iter(|| reference_f33b0b462621f168(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D72C6B9EB0E28C01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d72c6b9eb0e28c01(regime);
                    bencher.iter(|| rust_d72c6b9eb0e28c01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D72C6B9EB0E28C01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d72c6b9eb0e28c01(regime);
                    bencher.iter(|| reference_d72c6b9eb0e28c01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5BFAECB7C575D79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5bfaecb7c575d79(regime);
                    bencher.iter(|| rust_a5bfaecb7c575d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5BFAECB7C575D79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5bfaecb7c575d79(regime);
                    bencher.iter(|| reference_a5bfaecb7c575d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C804171C1FA116B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c804171c1fa116b(regime);
                    bencher.iter(|| rust_0c804171c1fa116b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C804171C1FA116B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c804171c1fa116b(regime);
                    bencher.iter(|| reference_0c804171c1fa116b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1994D1CB00819BBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1994d1cb00819bbf(regime);
                    bencher.iter(|| rust_1994d1cb00819bbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1994D1CB00819BBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1994d1cb00819bbf(regime);
                    bencher.iter(|| reference_1994d1cb00819bbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4D02B448879F702.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4d02b448879f702(regime);
                    bencher.iter(|| rust_a4d02b448879f702(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4D02B448879F702.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4d02b448879f702(regime);
                    bencher.iter(|| reference_a4d02b448879f702(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFE1374B1CAD0BCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afe1374b1cad0bcf(regime);
                    bencher.iter(|| rust_afe1374b1cad0bcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFE1374B1CAD0BCF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afe1374b1cad0bcf(regime);
                    bencher.iter(|| reference_afe1374b1cad0bcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0FDE922436C79D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0fde922436c79d1(regime);
                    bencher.iter(|| rust_f0fde922436c79d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0FDE922436C79D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0fde922436c79d1(regime);
                    bencher.iter(|| reference_f0fde922436c79d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11B0D650C57CC35D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11b0d650c57cc35d(regime);
                    bencher.iter(|| rust_11b0d650c57cc35d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11B0D650C57CC35D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11b0d650c57cc35d(regime);
                    bencher.iter(|| reference_11b0d650c57cc35d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37933CCFF97ACA54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37933ccff97aca54(regime);
                    bencher.iter(|| rust_37933ccff97aca54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37933CCFF97ACA54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37933ccff97aca54(regime);
                    bencher.iter(|| reference_37933ccff97aca54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4818398EB300632B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4818398eb300632b(regime);
                    bencher.iter(|| rust_4818398eb300632b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4818398EB300632B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4818398eb300632b(regime);
                    bencher.iter(|| reference_4818398eb300632b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE17116BD544A226.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae17116bd544a226(regime);
                    bencher.iter(|| rust_ae17116bd544a226(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE17116BD544A226.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae17116bd544a226(regime);
                    bencher.iter(|| reference_ae17116bd544a226(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BAD166FC48EA6237.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bad166fc48ea6237(regime);
                    bencher.iter(|| rust_bad166fc48ea6237(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAD166FC48EA6237.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bad166fc48ea6237(regime);
                    bencher.iter(|| reference_bad166fc48ea6237(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0773332312896170.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0773332312896170(regime);
                    bencher.iter(|| rust_0773332312896170(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0773332312896170.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0773332312896170(regime);
                    bencher.iter(|| reference_0773332312896170(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10D4FA630B73AF4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10d4fa630b73af4b(regime);
                    bencher.iter(|| rust_10d4fa630b73af4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10D4FA630B73AF4B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10d4fa630b73af4b(regime);
                    bencher.iter(|| reference_10d4fa630b73af4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1242C891F9B0C17B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1242c891f9b0c17b(regime);
                    bencher.iter(|| native_1242c891f9b0c17b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1242C891F9B0C17B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1242c891f9b0c17b(regime);
                    bencher.iter(|| rust_1242c891f9b0c17b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1242C891F9B0C17B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1242c891f9b0c17b(regime);
                    bencher.iter(|| reference_1242c891f9b0c17b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17915D7D7C04E3FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17915d7d7c04e3fc(regime);
                    bencher.iter(|| rust_17915d7d7c04e3fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17915D7D7C04E3FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17915d7d7c04e3fc(regime);
                    bencher.iter(|| reference_17915d7d7c04e3fc(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_515DBD70FF9CFBDA , REFERENCE_515DBD70FF9CFBDA , RUST_807AA0256198497B , REFERENCE_807AA0256198497B , RUST_F7614A9B31EBEF39 , REFERENCE_F7614A9B31EBEF39 , RUST_0FFA444C851A3D14 , REFERENCE_0FFA444C851A3D14 , RUST_1247590A9B604156 , REFERENCE_1247590A9B604156 , RUST_18DBEFE8E5212473 , REFERENCE_18DBEFE8E5212473 , RUST_482C9009207CA9C6 , REFERENCE_482C9009207CA9C6 , RUST_50D0A6A77BD43D63 , REFERENCE_50D0A6A77BD43D63 , RUST_51EF4F70C5BDDA7B , REFERENCE_51EF4F70C5BDDA7B , RUST_922ED7C86EE829B1 , REFERENCE_922ED7C86EE829B1 , RUST_9A2AD0997161AA64 , REFERENCE_9A2AD0997161AA64 , RUST_A5EE0FBCDC98BC15 , REFERENCE_A5EE0FBCDC98BC15 , RUST_B3605117C5BE7E24 , REFERENCE_B3605117C5BE7E24 , RUST_B37DEDF47E22CCBC , REFERENCE_B37DEDF47E22CCBC , RUST_F04328B7517CF62C , REFERENCE_F04328B7517CF62C , RUST_F33B0B462621F168 , REFERENCE_F33B0B462621F168 , RUST_D72C6B9EB0E28C01 , REFERENCE_D72C6B9EB0E28C01 , RUST_A5BFAECB7C575D79 , REFERENCE_A5BFAECB7C575D79 , RUST_0C804171C1FA116B , REFERENCE_0C804171C1FA116B , RUST_1994D1CB00819BBF , REFERENCE_1994D1CB00819BBF , RUST_A4D02B448879F702 , REFERENCE_A4D02B448879F702 , RUST_AFE1374B1CAD0BCF , REFERENCE_AFE1374B1CAD0BCF , RUST_F0FDE922436C79D1 , REFERENCE_F0FDE922436C79D1 , RUST_11B0D650C57CC35D , REFERENCE_11B0D650C57CC35D , RUST_37933CCFF97ACA54 , REFERENCE_37933CCFF97ACA54 , RUST_4818398EB300632B , REFERENCE_4818398EB300632B , RUST_AE17116BD544A226 , REFERENCE_AE17116BD544A226 , RUST_BAD166FC48EA6237 , REFERENCE_BAD166FC48EA6237 , RUST_0773332312896170 , REFERENCE_0773332312896170 , RUST_10D4FA630B73AF4B , REFERENCE_10D4FA630B73AF4B , NATIVE_1242C891F9B0C17B , RUST_1242C891F9B0C17B , REFERENCE_1242C891F9B0C17B , RUST_17915D7D7C04E3FC , REFERENCE_17915D7D7C04E3FC] , } , } ,);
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
