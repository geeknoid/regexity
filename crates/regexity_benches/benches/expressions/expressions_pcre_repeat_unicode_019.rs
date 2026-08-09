//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_019";
regexity::regex!(Native0, "\\\"([^\\\"]*)\\\"", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\\"([^\\\"]*)\\\"", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "Duplicate entry '(.*)' for key", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "Duplicate entry '(.*)' for key", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "rv:1\\.9(.*)Gecko", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "rv:1\\.9(.*)Gecko", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "Version/(.*) Safari", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "Version/(.*) Safari", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "croak \"([^\"]*)\\\\n\"", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "croak \"([^\"]*)\\\\n\"", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "body\\{font-family:(.*);", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "body\\{font-family:(.*);", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\|([^[:alnum:]]*)go[\\n[:space:]]",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\|([^[:alnum:]]*)go[\\n[:space:]]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\|([^[:alnum:]]*)sh[\\n[:space:]]",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\|([^[:alnum:]]*)sh[\\n[:space:]]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\|([^[:alnum:]]*)text[\\n[:space:]]",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\|([^[:alnum:]]*)text[\\n[:space:]]",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\|([^[:alnum:]]*)js[\\n[:space:]]",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\|([^[:alnum:]]*)js[\\n[:space:]]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\|([^[:alnum:]]*)md[\\n[:space:]]",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\|([^[:alnum:]]*)md[\\n[:space:]]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\|([^[:alnum:]]*)d2[\\n[:space:]]",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\|([^[:alnum:]]*)d2[\\n[:space:]]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "SQLSTATE\\[23000]: Integrity constraint violation: 1062 Duplicate entry '(?<technicalName>.*)' for key 'shipping_method.uniq\\.technical_name'",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "SQLSTATE\\[23000]: Integrity constraint violation: 1062 Duplicate entry '(?<technicalName>.*)' for key 'shipping_method.uniq\\.technical_name'",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "SQLSTATE\\[23000]: Integrity constraint violation: 1062 Duplicate entry '(?<technicalName>.*)' for key 'payment_method.uniq\\.technical_name'",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "SQLSTATE\\[23000]: Integrity constraint violation: 1062 Duplicate entry '(?<technicalName>.*)' for key 'payment_method.uniq\\.technical_name'",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "http(s?)://(.+)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "http(s?)://(.+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\((freebsd)(\\d+)\\.(\\d+)\\)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\((freebsd)(\\d+)\\.(\\d+)\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "; (SAMSUNG-)([A-Za-z0-9\\-]{0,50}).{0,200} Build/",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "; (SAMSUNG-)([A-Za-z0-9\\-]{0,50}).{0,200} Build/",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "Valve Steam (GameOverlay).{1,200}Chrome/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "Valve Steam (GameOverlay).{1,200}Chrome/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, " (Kindle)/(\\d+\\.\\d+)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, " (Kindle)/(\\d+\\.\\d+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    " (BoxNotes)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    " (BoxNotes)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "PAN (GlobalProtect)/(\\d+)\\.(\\d+)\\.(\\d+) .{1,100} \\(X11; Linux x86_64\\)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "PAN (GlobalProtect)/(\\d+)\\.(\\d+)\\.(\\d+) .{1,100} \\(X11; Linux x86_64\\)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "Outlook-(iOS)/\\d+\\.\\d+\\.prod\\.iphone",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "Outlook-(iOS)/\\d+\\.\\d+\\.prod\\.iphone",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "Valve Steam (Gamepad)/Steam Deck.{1,200}Chrome/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "Valve Steam (Gamepad)/Steam Deck.{1,200}Chrome/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\[(Pinterest)/[^\\]]{1,50}\\]", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\[(Pinterest)/[^\\]]{1,50}\\]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "HbbTV/1\\.1\\.1 \\(; (Philips);.{0,200}NETTV/3",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "HbbTV/1\\.1\\.1 \\(; (Philips);.{0,200}NETTV/3",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "HbbTV/1\\.1\\.1 \\(; (Philips);.{0,200}NETTV/2",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "HbbTV/1\\.1\\.1 \\(; (Philips);.{0,200}NETTV/2",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "HbbTV/1\\.1\\.1 \\(; (Philips);.{0,200}NETTV/4",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "HbbTV/1\\.1\\.1 \\(; (Philips);.{0,200}NETTV/4",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "src=[\"']([^\"']+)[\"']", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "src=[\"']([^\"']+)[\"']", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    ",\\/[Pp][Oo][Ww][Ee][Rr][Ss][Hh][Ee][Ll][Ll][^\\n]{0,50},Kerberos,true,[^\\n]{0,50},200,0,,,,[^\\n]{0,2000};OnEndRequest\\.End\\.ContentType=application\\/soap\\+xml charset UTF-8;S:ServiceCommonMetadata\\.HttpMethod=POST;",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    ",\\/[Pp][Oo][Ww][Ee][Rr][Ss][Hh][Ee][Ll][Ll][^\\n]{0,50},Kerberos,true,[^\\n]{0,50},200,0,,,,[^\\n]{0,2000};OnEndRequest\\.End\\.ContentType=application\\/soap\\+xml charset UTF-8;S:ServiceCommonMetadata\\.HttpMethod=POST;",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "=head[1-6]\\s+(.*)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "=head[1-6]\\s+(.*)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "defaultValue\\([\"'].*?:?.*?[\"']\\)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "defaultValue\\([\"'].*?:?.*?[\"']\\)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "data:text/html[,;][\\sa-z0-9]*", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "data:text/html[,;][\\sa-z0-9]*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6227usize,
        id: "9f3c7090bcc34436",
        pattern: "\\\"([^\\\"]*)\\\"",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/SNMP_util.pm",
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
        index: 4809usize,
        id: "a2e10197628f5c89",
        pattern: "Duplicate entry '(.*)' for key",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/Product/DataAbstractionLayer/ProductExceptionHandler.php",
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
        index: 13714usize,
        id: "a8d48317b89cdc85",
        pattern: "rv:1\\.9(.*)Gecko",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Utils/UserAgentParser.php",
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
        index: 5232usize,
        id: "b4d03f56cb4453c5",
        pattern: "Version/(.*) Safari",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Utils/UserAgentParser.php",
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
        index: 13172usize,
        id: "e6780ddadd48c514",
        pattern: "croak \"([^\"]*)\\\\n\"",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/utils/pl2pm.PL",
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
        index: 13113usize,
        id: "eb7ce620746531b6",
        pattern: "body\\{font-family:(.*);",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Storefront/Theme/Validator/SCSSValidator.php",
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
        index: 8548usize,
        id: "352b336008d777f7",
        pattern: "\\|([^[:alnum:]]*)go[\\n[:space:]]",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/d2lang/d2-vscode/blob/23346fb575b1eb309b75a331315d4424e99a2fb1/syntaxes/d2.tmLanguage.json",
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
        index: 8551usize,
        id: "36c2748945f79218",
        pattern: "\\|([^[:alnum:]]*)sh[\\n[:space:]]",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/d2lang/d2-vscode/blob/23346fb575b1eb309b75a331315d4424e99a2fb1/syntaxes/d2.tmLanguage.json",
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
        index: 8552usize,
        id: "440d6e14f01834dc",
        pattern: "\\|([^[:alnum:]]*)text[\\n[:space:]]",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/d2lang/d2-vscode/blob/23346fb575b1eb309b75a331315d4424e99a2fb1/syntaxes/d2.tmLanguage.json",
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
        index: 8549usize,
        id: "9f77ec8ca2420d08",
        pattern: "\\|([^[:alnum:]]*)js[\\n[:space:]]",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/d2lang/d2-vscode/blob/23346fb575b1eb309b75a331315d4424e99a2fb1/syntaxes/d2.tmLanguage.json",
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
        index: 8550usize,
        id: "ccbe38ecbd2bb2ea",
        pattern: "\\|([^[:alnum:]]*)md[\\n[:space:]]",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/d2lang/d2-vscode/blob/23346fb575b1eb309b75a331315d4424e99a2fb1/syntaxes/d2.tmLanguage.json",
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
        index: 8547usize,
        id: "f76f01b84b376cfb",
        pattern: "\\|([^[:alnum:]]*)d2[\\n[:space:]]",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/d2lang/d2-vscode/blob/23346fb575b1eb309b75a331315d4424e99a2fb1/syntaxes/d2.tmLanguage.json",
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
        index: 5147usize,
        id: "cd860e21b565a930",
        pattern: "SQLSTATE\\[23000]: Integrity constraint violation: 1062 Duplicate entry '(?<technicalName>.*)' for key 'shipping_method.uniq\\.technical_name'",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/DataAbstractionLayer/TechnicalNameExceptionHandler.php",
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
        index: 5146usize,
        id: "ce56d03c45136982",
        pattern: "SQLSTATE\\[23000]: Integrity constraint violation: 1062 Duplicate entry '(?<technicalName>.*)' for key 'payment_method.uniq\\.technical_name'",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/DataAbstractionLayer/TechnicalNameExceptionHandler.php",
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
        index: 13368usize,
        id: "8a5f4c655825a382",
        pattern: "http(s?)://(.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 6401usize,
        id: "c74858a551cd2888",
        pattern: "\\((freebsd)(\\d+)\\.(\\d+)\\)",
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
        index: 3748usize,
        id: "b1a119b6330c5780",
        pattern: "; (SAMSUNG-)([A-Za-z0-9\\-]{0,50}).{0,200} Build/",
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
        index: 5228usize,
        id: "6253707f15ab744e",
        pattern: "Valve Steam (GameOverlay).{1,200}Chrome/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 118usize,
        id: "8773ede7c977b00f",
        pattern: " (Kindle)/(\\d+\\.\\d+)",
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
        index: 112usize,
        id: "53d27590228c4241",
        pattern: " (BoxNotes)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 5047usize,
        id: "e8d40d267dc303fb",
        pattern: "PAN (GlobalProtect)/(\\d+)\\.(\\d+)\\.(\\d+) .{1,100} \\(X11; Linux x86_64\\)",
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
        index: 5042usize,
        id: "1f091a8d297511e2",
        pattern: "Outlook-(iOS)/\\d+\\.\\d+\\.prod\\.iphone",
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
        index: 5229usize,
        id: "26c6b71e7484dd2b",
        pattern: "Valve Steam (Gamepad)/Steam Deck.{1,200}Chrome/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 7336usize,
        id: "19f6b1294ef333bc",
        pattern: "\\[(Pinterest)/[^\\]]{1,50}\\]",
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
        index: 4884usize,
        id: "67f3854a99900a88",
        pattern: "HbbTV/1\\.1\\.1 \\(; (Philips);.{0,200}NETTV/3",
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
        index: 4883usize,
        id: "67f3864a99900c3b",
        pattern: "HbbTV/1\\.1\\.1 \\(; (Philips);.{0,200}NETTV/2",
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
        index: 4885usize,
        id: "67f38c4a9990166d",
        pattern: "HbbTV/1\\.1\\.1 \\(; (Philips);.{0,200}NETTV/4",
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
        index: 13765usize,
        id: "81970bab9514791d",
        pattern: "src=[\"']([^\"']+)[\"']",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/blocks/cover.php",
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
        index: 3277usize,
        id: "fe2d0891e5509080",
        pattern: ",\\/[Pp][Oo][Ww][Ee][Rr][Ss][Hh][Ee][Ll][Ll][^\\n]{0,50},Kerberos,true,[^\\n]{0,50},200,0,,,,[^\\n]{0,2000};OnEndRequest\\.End\\.ContentType=application\\/soap\\+xml charset UTF-8;S:ServiceCommonMetadata\\.HttpMethod=POST;",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_proxynotshell_owassrf_dec22.yar",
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
        index: 4505usize,
        id: "f5946b365ab0cfe5",
        pattern: "=head[1-6]\\s+(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/installhtml",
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
        index: 13199usize,
        id: "7d7f94526f65162f",
        pattern: "defaultValue\\([\"'].*?:?.*?[\"']\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/controllers/MigrateController.php",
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
        index: 13186usize,
        id: "74f06a6a468d712e",
        pattern: "data:text/html[,;][\\sa-z0-9]*",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/markdown_processor/parser.rb",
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
    fn setup_native_9f3c7090bcc34436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9F3C7090BCC34436,
        GROUP_NAME,
        "count_pcre_pattern_9f3c7090bcc34436"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9f3c7090bcc34436)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f3c7090bcc34436)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f3c7090bcc34436)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f3c7090bcc34436)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f3c7090bcc34436)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f3c7090bcc34436)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f3c7090bcc34436)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f3c7090bcc34436)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f3c7090bcc34436)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f3c7090bcc34436)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f3c7090bcc34436)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f3c7090bcc34436)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f3c7090bcc34436)]
    fn native_9f3c7090bcc34436(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f3c7090bcc34436"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f3c7090bcc34436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F3C7090BCC34436,
        GROUP_NAME,
        "count_rust_pattern_9f3c7090bcc34436"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f3c7090bcc34436)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f3c7090bcc34436)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f3c7090bcc34436)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f3c7090bcc34436)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f3c7090bcc34436)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f3c7090bcc34436)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f3c7090bcc34436)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f3c7090bcc34436)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f3c7090bcc34436)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f3c7090bcc34436)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f3c7090bcc34436)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f3c7090bcc34436)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f3c7090bcc34436)]
    fn rust_9f3c7090bcc34436(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f3c7090bcc34436"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f3c7090bcc34436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F3C7090BCC34436,
        GROUP_NAME,
        "count_rust_pattern_9f3c7090bcc34436"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f3c7090bcc34436)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f3c7090bcc34436)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f3c7090bcc34436)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f3c7090bcc34436)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f3c7090bcc34436)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f3c7090bcc34436)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f3c7090bcc34436)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f3c7090bcc34436)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f3c7090bcc34436)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f3c7090bcc34436)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f3c7090bcc34436)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f3c7090bcc34436)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f3c7090bcc34436)]
    fn reference_9f3c7090bcc34436(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f3c7090bcc34436"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2e10197628f5c89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2E10197628F5C89,
        GROUP_NAME,
        "count_rust_duplicate_entry_for_key_a2e10197628f5c89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2e10197628f5c89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2e10197628f5c89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2e10197628f5c89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2e10197628f5c89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2e10197628f5c89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2e10197628f5c89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2e10197628f5c89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2e10197628f5c89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2e10197628f5c89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2e10197628f5c89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2e10197628f5c89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2e10197628f5c89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2e10197628f5c89)]
    fn rust_a2e10197628f5c89(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2e10197628f5c89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2e10197628f5c89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2E10197628F5C89,
        GROUP_NAME,
        "count_rust_duplicate_entry_for_key_a2e10197628f5c89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2e10197628f5c89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2e10197628f5c89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2e10197628f5c89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2e10197628f5c89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2e10197628f5c89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2e10197628f5c89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2e10197628f5c89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2e10197628f5c89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2e10197628f5c89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2e10197628f5c89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2e10197628f5c89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2e10197628f5c89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2e10197628f5c89)]
    fn reference_a2e10197628f5c89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2e10197628f5c89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8d48317b89cdc85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8D48317B89CDC85,
        GROUP_NAME,
        "count_rust_rv_1_9_gecko_a8d48317b89cdc85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8d48317b89cdc85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8d48317b89cdc85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8d48317b89cdc85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8d48317b89cdc85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8d48317b89cdc85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8d48317b89cdc85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8d48317b89cdc85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8d48317b89cdc85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8d48317b89cdc85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8d48317b89cdc85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8d48317b89cdc85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8d48317b89cdc85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8d48317b89cdc85)]
    fn rust_a8d48317b89cdc85(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8d48317b89cdc85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8d48317b89cdc85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8D48317B89CDC85,
        GROUP_NAME,
        "count_rust_rv_1_9_gecko_a8d48317b89cdc85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8d48317b89cdc85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8d48317b89cdc85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8d48317b89cdc85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8d48317b89cdc85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8d48317b89cdc85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8d48317b89cdc85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8d48317b89cdc85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8d48317b89cdc85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8d48317b89cdc85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8d48317b89cdc85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8d48317b89cdc85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8d48317b89cdc85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8d48317b89cdc85)]
    fn reference_a8d48317b89cdc85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8d48317b89cdc85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4d03f56cb4453c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4D03F56CB4453C5,
        GROUP_NAME,
        "count_rust_version_safari_b4d03f56cb4453c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4d03f56cb4453c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4d03f56cb4453c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4d03f56cb4453c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4d03f56cb4453c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4d03f56cb4453c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4d03f56cb4453c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4d03f56cb4453c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4d03f56cb4453c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4d03f56cb4453c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4d03f56cb4453c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4d03f56cb4453c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4d03f56cb4453c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4d03f56cb4453c5)]
    fn rust_b4d03f56cb4453c5(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4d03f56cb4453c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4d03f56cb4453c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4D03F56CB4453C5,
        GROUP_NAME,
        "count_rust_version_safari_b4d03f56cb4453c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4d03f56cb4453c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4d03f56cb4453c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4d03f56cb4453c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4d03f56cb4453c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4d03f56cb4453c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4d03f56cb4453c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4d03f56cb4453c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4d03f56cb4453c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4d03f56cb4453c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4d03f56cb4453c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4d03f56cb4453c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4d03f56cb4453c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4d03f56cb4453c5)]
    fn reference_b4d03f56cb4453c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4d03f56cb4453c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6780ddadd48c514(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6780DDADD48C514,
        GROUP_NAME,
        "count_rust_croak_n_e6780ddadd48c514"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6780ddadd48c514)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6780ddadd48c514)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6780ddadd48c514)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6780ddadd48c514)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6780ddadd48c514)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6780ddadd48c514)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6780ddadd48c514)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6780ddadd48c514)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6780ddadd48c514)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6780ddadd48c514)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6780ddadd48c514)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6780ddadd48c514)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6780ddadd48c514)]
    fn rust_e6780ddadd48c514(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6780ddadd48c514"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6780ddadd48c514(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6780DDADD48C514,
        GROUP_NAME,
        "count_rust_croak_n_e6780ddadd48c514"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6780ddadd48c514)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6780ddadd48c514)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6780ddadd48c514)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6780ddadd48c514)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6780ddadd48c514)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6780ddadd48c514)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6780ddadd48c514)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6780ddadd48c514)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6780ddadd48c514)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6780ddadd48c514)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6780ddadd48c514)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6780ddadd48c514)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6780ddadd48c514)]
    fn reference_e6780ddadd48c514(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6780ddadd48c514"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb7ce620746531b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB7CE620746531B6,
        GROUP_NAME,
        "count_rust_body_font_family_eb7ce620746531b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb7ce620746531b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb7ce620746531b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb7ce620746531b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb7ce620746531b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb7ce620746531b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb7ce620746531b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb7ce620746531b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb7ce620746531b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb7ce620746531b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb7ce620746531b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb7ce620746531b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb7ce620746531b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb7ce620746531b6)]
    fn rust_eb7ce620746531b6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb7ce620746531b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb7ce620746531b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB7CE620746531B6,
        GROUP_NAME,
        "count_rust_body_font_family_eb7ce620746531b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb7ce620746531b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb7ce620746531b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb7ce620746531b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb7ce620746531b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb7ce620746531b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb7ce620746531b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb7ce620746531b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb7ce620746531b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb7ce620746531b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb7ce620746531b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb7ce620746531b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb7ce620746531b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb7ce620746531b6)]
    fn reference_eb7ce620746531b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb7ce620746531b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_352b336008d777f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_352B336008D777F7,
        GROUP_NAME,
        "count_pcre_alnum_go_n_space_352b336008d777f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_352b336008d777f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_352b336008d777f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_352b336008d777f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_352b336008d777f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_352b336008d777f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_352b336008d777f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_352b336008d777f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_352b336008d777f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_352b336008d777f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_352b336008d777f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_352b336008d777f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_352b336008d777f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_352b336008d777f7)]
    fn native_352b336008d777f7(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_352b336008d777f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_352b336008d777f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_352B336008D777F7,
        GROUP_NAME,
        "count_rust_alnum_go_n_space_352b336008d777f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_352b336008d777f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_352b336008d777f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_352b336008d777f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_352b336008d777f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_352b336008d777f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_352b336008d777f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_352b336008d777f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_352b336008d777f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_352b336008d777f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_352b336008d777f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_352b336008d777f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_352b336008d777f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_352b336008d777f7)]
    fn rust_352b336008d777f7(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_352b336008d777f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_352b336008d777f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_352B336008D777F7,
        GROUP_NAME,
        "count_rust_alnum_go_n_space_352b336008d777f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_352b336008d777f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_352b336008d777f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_352b336008d777f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_352b336008d777f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_352b336008d777f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_352b336008d777f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_352b336008d777f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_352b336008d777f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_352b336008d777f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_352b336008d777f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_352b336008d777f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_352b336008d777f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_352b336008d777f7)]
    fn reference_352b336008d777f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_352b336008d777f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36c2748945f79218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36C2748945F79218,
        GROUP_NAME,
        "count_pcre_alnum_sh_n_space_36c2748945f79218"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36c2748945f79218)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36c2748945f79218)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36c2748945f79218)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36c2748945f79218)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36c2748945f79218)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36c2748945f79218)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36c2748945f79218)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36c2748945f79218)]
    #[bench::space_run(args = (8usize), setup = setup_native_36c2748945f79218)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36c2748945f79218)]
    #[bench::alternating(args = (10usize), setup = setup_native_36c2748945f79218)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36c2748945f79218)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36c2748945f79218)]
    fn native_36c2748945f79218(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36c2748945f79218"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36c2748945f79218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36C2748945F79218,
        GROUP_NAME,
        "count_rust_alnum_sh_n_space_36c2748945f79218"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36c2748945f79218)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36c2748945f79218)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36c2748945f79218)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36c2748945f79218)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36c2748945f79218)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36c2748945f79218)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36c2748945f79218)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36c2748945f79218)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36c2748945f79218)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36c2748945f79218)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36c2748945f79218)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36c2748945f79218)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36c2748945f79218)]
    fn rust_36c2748945f79218(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36c2748945f79218"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36c2748945f79218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36C2748945F79218,
        GROUP_NAME,
        "count_rust_alnum_sh_n_space_36c2748945f79218"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36c2748945f79218)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36c2748945f79218)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36c2748945f79218)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36c2748945f79218)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36c2748945f79218)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36c2748945f79218)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36c2748945f79218)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36c2748945f79218)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36c2748945f79218)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36c2748945f79218)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36c2748945f79218)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36c2748945f79218)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36c2748945f79218)]
    fn reference_36c2748945f79218(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36c2748945f79218"
        );
        std::hint::black_box(result)
    }
    fn setup_native_440d6e14f01834dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_440D6E14F01834DC,
        GROUP_NAME,
        "count_pcre_alnum_text_n_space_440d6e14f01834dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_440d6e14f01834dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_440d6e14f01834dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_440d6e14f01834dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_440d6e14f01834dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_440d6e14f01834dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_440d6e14f01834dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_440d6e14f01834dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_440d6e14f01834dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_440d6e14f01834dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_440d6e14f01834dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_440d6e14f01834dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_440d6e14f01834dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_440d6e14f01834dc)]
    fn native_440d6e14f01834dc(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_440d6e14f01834dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_440d6e14f01834dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_440D6E14F01834DC,
        GROUP_NAME,
        "count_rust_alnum_text_n_space_440d6e14f01834dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_440d6e14f01834dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_440d6e14f01834dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_440d6e14f01834dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_440d6e14f01834dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_440d6e14f01834dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_440d6e14f01834dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_440d6e14f01834dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_440d6e14f01834dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_440d6e14f01834dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_440d6e14f01834dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_440d6e14f01834dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_440d6e14f01834dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_440d6e14f01834dc)]
    fn rust_440d6e14f01834dc(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_440d6e14f01834dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_440d6e14f01834dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_440D6E14F01834DC,
        GROUP_NAME,
        "count_rust_alnum_text_n_space_440d6e14f01834dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_440d6e14f01834dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_440d6e14f01834dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_440d6e14f01834dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_440d6e14f01834dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_440d6e14f01834dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_440d6e14f01834dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_440d6e14f01834dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_440d6e14f01834dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_440d6e14f01834dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_440d6e14f01834dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_440d6e14f01834dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_440d6e14f01834dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_440d6e14f01834dc)]
    fn reference_440d6e14f01834dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_440d6e14f01834dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9f77ec8ca2420d08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9F77EC8CA2420D08,
        GROUP_NAME,
        "count_pcre_alnum_js_n_space_9f77ec8ca2420d08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9f77ec8ca2420d08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f77ec8ca2420d08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f77ec8ca2420d08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f77ec8ca2420d08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f77ec8ca2420d08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f77ec8ca2420d08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f77ec8ca2420d08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f77ec8ca2420d08)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f77ec8ca2420d08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f77ec8ca2420d08)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f77ec8ca2420d08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f77ec8ca2420d08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f77ec8ca2420d08)]
    fn native_9f77ec8ca2420d08(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f77ec8ca2420d08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f77ec8ca2420d08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F77EC8CA2420D08,
        GROUP_NAME,
        "count_rust_alnum_js_n_space_9f77ec8ca2420d08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f77ec8ca2420d08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f77ec8ca2420d08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f77ec8ca2420d08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f77ec8ca2420d08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f77ec8ca2420d08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f77ec8ca2420d08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f77ec8ca2420d08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f77ec8ca2420d08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f77ec8ca2420d08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f77ec8ca2420d08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f77ec8ca2420d08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f77ec8ca2420d08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f77ec8ca2420d08)]
    fn rust_9f77ec8ca2420d08(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f77ec8ca2420d08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f77ec8ca2420d08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F77EC8CA2420D08,
        GROUP_NAME,
        "count_rust_alnum_js_n_space_9f77ec8ca2420d08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f77ec8ca2420d08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f77ec8ca2420d08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f77ec8ca2420d08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f77ec8ca2420d08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f77ec8ca2420d08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f77ec8ca2420d08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f77ec8ca2420d08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f77ec8ca2420d08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f77ec8ca2420d08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f77ec8ca2420d08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f77ec8ca2420d08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f77ec8ca2420d08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f77ec8ca2420d08)]
    fn reference_9f77ec8ca2420d08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f77ec8ca2420d08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ccbe38ecbd2bb2ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CCBE38ECBD2BB2EA,
        GROUP_NAME,
        "count_pcre_alnum_md_n_space_ccbe38ecbd2bb2ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ccbe38ecbd2bb2ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ccbe38ecbd2bb2ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ccbe38ecbd2bb2ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ccbe38ecbd2bb2ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ccbe38ecbd2bb2ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ccbe38ecbd2bb2ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ccbe38ecbd2bb2ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ccbe38ecbd2bb2ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_ccbe38ecbd2bb2ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ccbe38ecbd2bb2ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_ccbe38ecbd2bb2ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ccbe38ecbd2bb2ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ccbe38ecbd2bb2ea)]
    fn native_ccbe38ecbd2bb2ea(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ccbe38ecbd2bb2ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccbe38ecbd2bb2ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCBE38ECBD2BB2EA,
        GROUP_NAME,
        "count_rust_alnum_md_n_space_ccbe38ecbd2bb2ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ccbe38ecbd2bb2ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccbe38ecbd2bb2ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccbe38ecbd2bb2ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccbe38ecbd2bb2ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccbe38ecbd2bb2ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccbe38ecbd2bb2ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccbe38ecbd2bb2ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccbe38ecbd2bb2ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccbe38ecbd2bb2ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccbe38ecbd2bb2ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccbe38ecbd2bb2ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccbe38ecbd2bb2ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccbe38ecbd2bb2ea)]
    fn rust_ccbe38ecbd2bb2ea(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccbe38ecbd2bb2ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccbe38ecbd2bb2ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCBE38ECBD2BB2EA,
        GROUP_NAME,
        "count_rust_alnum_md_n_space_ccbe38ecbd2bb2ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccbe38ecbd2bb2ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccbe38ecbd2bb2ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccbe38ecbd2bb2ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccbe38ecbd2bb2ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccbe38ecbd2bb2ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccbe38ecbd2bb2ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccbe38ecbd2bb2ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccbe38ecbd2bb2ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccbe38ecbd2bb2ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccbe38ecbd2bb2ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccbe38ecbd2bb2ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccbe38ecbd2bb2ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccbe38ecbd2bb2ea)]
    fn reference_ccbe38ecbd2bb2ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccbe38ecbd2bb2ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f76f01b84b376cfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F76F01B84B376CFB,
        GROUP_NAME,
        "count_pcre_alnum_d2_n_space_f76f01b84b376cfb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f76f01b84b376cfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f76f01b84b376cfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f76f01b84b376cfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f76f01b84b376cfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f76f01b84b376cfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f76f01b84b376cfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f76f01b84b376cfb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f76f01b84b376cfb)]
    #[bench::space_run(args = (8usize), setup = setup_native_f76f01b84b376cfb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f76f01b84b376cfb)]
    #[bench::alternating(args = (10usize), setup = setup_native_f76f01b84b376cfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f76f01b84b376cfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f76f01b84b376cfb)]
    fn native_f76f01b84b376cfb(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f76f01b84b376cfb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f76f01b84b376cfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F76F01B84B376CFB,
        GROUP_NAME,
        "count_rust_alnum_d2_n_space_f76f01b84b376cfb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f76f01b84b376cfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f76f01b84b376cfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f76f01b84b376cfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f76f01b84b376cfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f76f01b84b376cfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f76f01b84b376cfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f76f01b84b376cfb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f76f01b84b376cfb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f76f01b84b376cfb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f76f01b84b376cfb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f76f01b84b376cfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f76f01b84b376cfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f76f01b84b376cfb)]
    fn rust_f76f01b84b376cfb(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f76f01b84b376cfb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f76f01b84b376cfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F76F01B84B376CFB,
        GROUP_NAME,
        "count_rust_alnum_d2_n_space_f76f01b84b376cfb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f76f01b84b376cfb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f76f01b84b376cfb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f76f01b84b376cfb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f76f01b84b376cfb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f76f01b84b376cfb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f76f01b84b376cfb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f76f01b84b376cfb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f76f01b84b376cfb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f76f01b84b376cfb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f76f01b84b376cfb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f76f01b84b376cfb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f76f01b84b376cfb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f76f01b84b376cfb)]
    fn reference_f76f01b84b376cfb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f76f01b84b376cfb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd860e21b565a930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD860E21B565A930,
        GROUP_NAME,
        "count_rust_sqlstate_23000_integrity_con_cd860e21b565a930"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd860e21b565a930)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd860e21b565a930)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd860e21b565a930)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd860e21b565a930)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd860e21b565a930)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd860e21b565a930)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd860e21b565a930)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd860e21b565a930)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd860e21b565a930)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd860e21b565a930)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd860e21b565a930)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd860e21b565a930)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd860e21b565a930)]
    fn rust_cd860e21b565a930(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd860e21b565a930"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd860e21b565a930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD860E21B565A930,
        GROUP_NAME,
        "count_rust_sqlstate_23000_integrity_con_cd860e21b565a930"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd860e21b565a930)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd860e21b565a930)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd860e21b565a930)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd860e21b565a930)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd860e21b565a930)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd860e21b565a930)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd860e21b565a930)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd860e21b565a930)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd860e21b565a930)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd860e21b565a930)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd860e21b565a930)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd860e21b565a930)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd860e21b565a930)]
    fn reference_cd860e21b565a930(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd860e21b565a930"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce56d03c45136982(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE56D03C45136982,
        GROUP_NAME,
        "count_rust_sqlstate_23000_integrity_con_ce56d03c45136982"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce56d03c45136982)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce56d03c45136982)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce56d03c45136982)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce56d03c45136982)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce56d03c45136982)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce56d03c45136982)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce56d03c45136982)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce56d03c45136982)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce56d03c45136982)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce56d03c45136982)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce56d03c45136982)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce56d03c45136982)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce56d03c45136982)]
    fn rust_ce56d03c45136982(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce56d03c45136982"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce56d03c45136982(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE56D03C45136982,
        GROUP_NAME,
        "count_rust_sqlstate_23000_integrity_con_ce56d03c45136982"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce56d03c45136982)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce56d03c45136982)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce56d03c45136982)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce56d03c45136982)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce56d03c45136982)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce56d03c45136982)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce56d03c45136982)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce56d03c45136982)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce56d03c45136982)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce56d03c45136982)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce56d03c45136982)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce56d03c45136982)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce56d03c45136982)]
    fn reference_ce56d03c45136982(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce56d03c45136982"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a5f4c655825a382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A5F4C655825A382,
        GROUP_NAME,
        "count_rust_http_s_8a5f4c655825a382"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a5f4c655825a382)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a5f4c655825a382)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a5f4c655825a382)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a5f4c655825a382)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a5f4c655825a382)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a5f4c655825a382)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a5f4c655825a382)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a5f4c655825a382)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a5f4c655825a382)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a5f4c655825a382)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a5f4c655825a382)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a5f4c655825a382)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a5f4c655825a382)]
    fn rust_8a5f4c655825a382(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a5f4c655825a382"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a5f4c655825a382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A5F4C655825A382,
        GROUP_NAME,
        "count_rust_http_s_8a5f4c655825a382"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a5f4c655825a382)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a5f4c655825a382)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a5f4c655825a382)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a5f4c655825a382)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a5f4c655825a382)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a5f4c655825a382)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a5f4c655825a382)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a5f4c655825a382)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a5f4c655825a382)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a5f4c655825a382)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a5f4c655825a382)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a5f4c655825a382)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a5f4c655825a382)]
    fn reference_8a5f4c655825a382(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a5f4c655825a382"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c74858a551cd2888(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C74858A551CD2888,
        GROUP_NAME,
        "count_pcre_freebsd_d_d_c74858a551cd2888"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c74858a551cd2888)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c74858a551cd2888)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c74858a551cd2888)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c74858a551cd2888)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c74858a551cd2888)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c74858a551cd2888)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c74858a551cd2888)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c74858a551cd2888)]
    #[bench::space_run(args = (8usize), setup = setup_native_c74858a551cd2888)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c74858a551cd2888)]
    #[bench::alternating(args = (10usize), setup = setup_native_c74858a551cd2888)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c74858a551cd2888)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c74858a551cd2888)]
    fn native_c74858a551cd2888(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c74858a551cd2888"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c74858a551cd2888(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C74858A551CD2888,
        GROUP_NAME,
        "count_rust_freebsd_d_d_c74858a551cd2888"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c74858a551cd2888)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c74858a551cd2888)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c74858a551cd2888)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c74858a551cd2888)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c74858a551cd2888)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c74858a551cd2888)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c74858a551cd2888)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c74858a551cd2888)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c74858a551cd2888)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c74858a551cd2888)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c74858a551cd2888)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c74858a551cd2888)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c74858a551cd2888)]
    fn rust_c74858a551cd2888(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c74858a551cd2888"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c74858a551cd2888(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C74858A551CD2888,
        GROUP_NAME,
        "count_rust_freebsd_d_d_c74858a551cd2888"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c74858a551cd2888)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c74858a551cd2888)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c74858a551cd2888)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c74858a551cd2888)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c74858a551cd2888)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c74858a551cd2888)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c74858a551cd2888)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c74858a551cd2888)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c74858a551cd2888)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c74858a551cd2888)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c74858a551cd2888)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c74858a551cd2888)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c74858a551cd2888)]
    fn reference_c74858a551cd2888(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c74858a551cd2888"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1a119b6330c5780(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1A119B6330C5780,
        GROUP_NAME,
        "count_pcre_samsung_a_za_z0_b1a119b6330c5780"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1a119b6330c5780)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1a119b6330c5780)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1a119b6330c5780)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1a119b6330c5780)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1a119b6330c5780)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1a119b6330c5780)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1a119b6330c5780)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1a119b6330c5780)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1a119b6330c5780)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1a119b6330c5780)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1a119b6330c5780)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1a119b6330c5780)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1a119b6330c5780)]
    fn native_b1a119b6330c5780(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1a119b6330c5780"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1a119b6330c5780(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1A119B6330C5780,
        GROUP_NAME,
        "count_rust_samsung_a_za_z0_b1a119b6330c5780"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1a119b6330c5780)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1a119b6330c5780)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1a119b6330c5780)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1a119b6330c5780)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1a119b6330c5780)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1a119b6330c5780)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1a119b6330c5780)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1a119b6330c5780)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1a119b6330c5780)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1a119b6330c5780)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1a119b6330c5780)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1a119b6330c5780)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1a119b6330c5780)]
    fn rust_b1a119b6330c5780(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1a119b6330c5780"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1a119b6330c5780(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1A119B6330C5780,
        GROUP_NAME,
        "count_rust_samsung_a_za_z0_b1a119b6330c5780"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1a119b6330c5780)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1a119b6330c5780)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1a119b6330c5780)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1a119b6330c5780)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1a119b6330c5780)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1a119b6330c5780)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1a119b6330c5780)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1a119b6330c5780)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1a119b6330c5780)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1a119b6330c5780)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1a119b6330c5780)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1a119b6330c5780)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1a119b6330c5780)]
    fn reference_b1a119b6330c5780(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1a119b6330c5780"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6253707f15ab744e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6253707F15AB744E,
        GROUP_NAME,
        "count_pcre_valve_steam_gameoverlay_1_6253707f15ab744e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6253707f15ab744e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6253707f15ab744e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6253707f15ab744e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6253707f15ab744e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6253707f15ab744e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6253707f15ab744e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6253707f15ab744e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6253707f15ab744e)]
    #[bench::space_run(args = (8usize), setup = setup_native_6253707f15ab744e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6253707f15ab744e)]
    #[bench::alternating(args = (10usize), setup = setup_native_6253707f15ab744e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6253707f15ab744e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6253707f15ab744e)]
    fn native_6253707f15ab744e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6253707f15ab744e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6253707f15ab744e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6253707F15AB744E,
        GROUP_NAME,
        "count_rust_valve_steam_gameoverlay_1_6253707f15ab744e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6253707f15ab744e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6253707f15ab744e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6253707f15ab744e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6253707f15ab744e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6253707f15ab744e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6253707f15ab744e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6253707f15ab744e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6253707f15ab744e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6253707f15ab744e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6253707f15ab744e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6253707f15ab744e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6253707f15ab744e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6253707f15ab744e)]
    fn rust_6253707f15ab744e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6253707f15ab744e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6253707f15ab744e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6253707F15AB744E,
        GROUP_NAME,
        "count_rust_valve_steam_gameoverlay_1_6253707f15ab744e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6253707f15ab744e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6253707f15ab744e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6253707f15ab744e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6253707f15ab744e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6253707f15ab744e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6253707f15ab744e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6253707f15ab744e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6253707f15ab744e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6253707f15ab744e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6253707f15ab744e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6253707f15ab744e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6253707f15ab744e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6253707f15ab744e)]
    fn reference_6253707f15ab744e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6253707f15ab744e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8773ede7c977b00f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8773EDE7C977B00F,
        GROUP_NAME,
        "count_pcre_kindle_d_d_8773ede7c977b00f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8773ede7c977b00f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8773ede7c977b00f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8773ede7c977b00f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8773ede7c977b00f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8773ede7c977b00f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8773ede7c977b00f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8773ede7c977b00f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8773ede7c977b00f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8773ede7c977b00f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8773ede7c977b00f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8773ede7c977b00f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8773ede7c977b00f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8773ede7c977b00f)]
    fn native_8773ede7c977b00f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8773ede7c977b00f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8773ede7c977b00f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8773EDE7C977B00F,
        GROUP_NAME,
        "count_rust_kindle_d_d_8773ede7c977b00f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8773ede7c977b00f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8773ede7c977b00f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8773ede7c977b00f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8773ede7c977b00f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8773ede7c977b00f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8773ede7c977b00f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8773ede7c977b00f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8773ede7c977b00f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8773ede7c977b00f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8773ede7c977b00f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8773ede7c977b00f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8773ede7c977b00f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8773ede7c977b00f)]
    fn rust_8773ede7c977b00f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8773ede7c977b00f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8773ede7c977b00f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8773EDE7C977B00F,
        GROUP_NAME,
        "count_rust_kindle_d_d_8773ede7c977b00f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8773ede7c977b00f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8773ede7c977b00f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8773ede7c977b00f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8773ede7c977b00f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8773ede7c977b00f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8773ede7c977b00f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8773ede7c977b00f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8773ede7c977b00f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8773ede7c977b00f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8773ede7c977b00f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8773ede7c977b00f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8773ede7c977b00f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8773ede7c977b00f)]
    fn reference_8773ede7c977b00f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8773ede7c977b00f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53d27590228c4241(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53D27590228C4241,
        GROUP_NAME,
        "count_pcre_boxnotes_d_d_d_53d27590228c4241"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53d27590228c4241)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53d27590228c4241)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53d27590228c4241)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53d27590228c4241)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53d27590228c4241)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53d27590228c4241)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53d27590228c4241)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53d27590228c4241)]
    #[bench::space_run(args = (8usize), setup = setup_native_53d27590228c4241)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53d27590228c4241)]
    #[bench::alternating(args = (10usize), setup = setup_native_53d27590228c4241)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53d27590228c4241)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53d27590228c4241)]
    fn native_53d27590228c4241(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53d27590228c4241"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53d27590228c4241(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53D27590228C4241,
        GROUP_NAME,
        "count_rust_boxnotes_d_d_d_53d27590228c4241"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53d27590228c4241)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53d27590228c4241)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53d27590228c4241)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53d27590228c4241)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53d27590228c4241)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53d27590228c4241)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53d27590228c4241)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53d27590228c4241)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53d27590228c4241)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53d27590228c4241)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53d27590228c4241)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53d27590228c4241)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53d27590228c4241)]
    fn rust_53d27590228c4241(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53d27590228c4241"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53d27590228c4241(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53D27590228C4241,
        GROUP_NAME,
        "count_rust_boxnotes_d_d_d_53d27590228c4241"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53d27590228c4241)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53d27590228c4241)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53d27590228c4241)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53d27590228c4241)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53d27590228c4241)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53d27590228c4241)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53d27590228c4241)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53d27590228c4241)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53d27590228c4241)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53d27590228c4241)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53d27590228c4241)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53d27590228c4241)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53d27590228c4241)]
    fn reference_53d27590228c4241(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53d27590228c4241"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e8d40d267dc303fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E8D40D267DC303FB,
        GROUP_NAME,
        "count_pcre_pan_globalprotect_d_d_e8d40d267dc303fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e8d40d267dc303fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e8d40d267dc303fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e8d40d267dc303fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e8d40d267dc303fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e8d40d267dc303fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e8d40d267dc303fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e8d40d267dc303fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e8d40d267dc303fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_e8d40d267dc303fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e8d40d267dc303fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_e8d40d267dc303fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e8d40d267dc303fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e8d40d267dc303fb)]
    fn native_e8d40d267dc303fb(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e8d40d267dc303fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8d40d267dc303fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8D40D267DC303FB,
        GROUP_NAME,
        "count_rust_pan_globalprotect_d_d_e8d40d267dc303fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8d40d267dc303fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8d40d267dc303fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8d40d267dc303fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8d40d267dc303fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8d40d267dc303fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8d40d267dc303fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8d40d267dc303fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8d40d267dc303fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8d40d267dc303fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8d40d267dc303fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8d40d267dc303fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8d40d267dc303fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8d40d267dc303fb)]
    fn rust_e8d40d267dc303fb(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8d40d267dc303fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8d40d267dc303fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8D40D267DC303FB,
        GROUP_NAME,
        "count_rust_pan_globalprotect_d_d_e8d40d267dc303fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8d40d267dc303fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8d40d267dc303fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8d40d267dc303fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8d40d267dc303fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8d40d267dc303fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8d40d267dc303fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8d40d267dc303fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8d40d267dc303fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8d40d267dc303fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8d40d267dc303fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8d40d267dc303fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8d40d267dc303fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8d40d267dc303fb)]
    fn reference_e8d40d267dc303fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8d40d267dc303fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f091a8d297511e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F091A8D297511E2,
        GROUP_NAME,
        "count_rust_outlook_ios_d_d_1f091a8d297511e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f091a8d297511e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f091a8d297511e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f091a8d297511e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f091a8d297511e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f091a8d297511e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f091a8d297511e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f091a8d297511e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f091a8d297511e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f091a8d297511e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f091a8d297511e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f091a8d297511e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f091a8d297511e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f091a8d297511e2)]
    fn rust_1f091a8d297511e2(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f091a8d297511e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f091a8d297511e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F091A8D297511E2,
        GROUP_NAME,
        "count_rust_outlook_ios_d_d_1f091a8d297511e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f091a8d297511e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f091a8d297511e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f091a8d297511e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f091a8d297511e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f091a8d297511e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f091a8d297511e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f091a8d297511e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f091a8d297511e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f091a8d297511e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f091a8d297511e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f091a8d297511e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f091a8d297511e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f091a8d297511e2)]
    fn reference_1f091a8d297511e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f091a8d297511e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26c6b71e7484dd2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26C6B71E7484DD2B,
        GROUP_NAME,
        "count_pcre_valve_steam_gamepad_steam_26c6b71e7484dd2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26c6b71e7484dd2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26c6b71e7484dd2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26c6b71e7484dd2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26c6b71e7484dd2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26c6b71e7484dd2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26c6b71e7484dd2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26c6b71e7484dd2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26c6b71e7484dd2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_26c6b71e7484dd2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26c6b71e7484dd2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_26c6b71e7484dd2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26c6b71e7484dd2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26c6b71e7484dd2b)]
    fn native_26c6b71e7484dd2b(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26c6b71e7484dd2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26c6b71e7484dd2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26C6B71E7484DD2B,
        GROUP_NAME,
        "count_rust_valve_steam_gamepad_steam_26c6b71e7484dd2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26c6b71e7484dd2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26c6b71e7484dd2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26c6b71e7484dd2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26c6b71e7484dd2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26c6b71e7484dd2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26c6b71e7484dd2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26c6b71e7484dd2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26c6b71e7484dd2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26c6b71e7484dd2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26c6b71e7484dd2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26c6b71e7484dd2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26c6b71e7484dd2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26c6b71e7484dd2b)]
    fn rust_26c6b71e7484dd2b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26c6b71e7484dd2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26c6b71e7484dd2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26C6B71E7484DD2B,
        GROUP_NAME,
        "count_rust_valve_steam_gamepad_steam_26c6b71e7484dd2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26c6b71e7484dd2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26c6b71e7484dd2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26c6b71e7484dd2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26c6b71e7484dd2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26c6b71e7484dd2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26c6b71e7484dd2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26c6b71e7484dd2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26c6b71e7484dd2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26c6b71e7484dd2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26c6b71e7484dd2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26c6b71e7484dd2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26c6b71e7484dd2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26c6b71e7484dd2b)]
    fn reference_26c6b71e7484dd2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26c6b71e7484dd2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19f6b1294ef333bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19F6B1294EF333BC,
        GROUP_NAME,
        "count_rust_pinterest_1_50_19f6b1294ef333bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19f6b1294ef333bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19f6b1294ef333bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19f6b1294ef333bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19f6b1294ef333bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19f6b1294ef333bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19f6b1294ef333bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19f6b1294ef333bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19f6b1294ef333bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19f6b1294ef333bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19f6b1294ef333bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19f6b1294ef333bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19f6b1294ef333bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19f6b1294ef333bc)]
    fn rust_19f6b1294ef333bc(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19f6b1294ef333bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19f6b1294ef333bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19F6B1294EF333BC,
        GROUP_NAME,
        "count_rust_pinterest_1_50_19f6b1294ef333bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19f6b1294ef333bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19f6b1294ef333bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19f6b1294ef333bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19f6b1294ef333bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19f6b1294ef333bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19f6b1294ef333bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19f6b1294ef333bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19f6b1294ef333bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19f6b1294ef333bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19f6b1294ef333bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19f6b1294ef333bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19f6b1294ef333bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19f6b1294ef333bc)]
    fn reference_19f6b1294ef333bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19f6b1294ef333bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67f3854a99900a88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67F3854A99900A88,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_67f3854a99900a88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67f3854a99900a88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67f3854a99900a88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67f3854a99900a88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67f3854a99900a88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67f3854a99900a88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67f3854a99900a88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67f3854a99900a88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67f3854a99900a88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67f3854a99900a88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67f3854a99900a88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67f3854a99900a88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67f3854a99900a88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67f3854a99900a88)]
    fn rust_67f3854a99900a88(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67f3854a99900a88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67f3854a99900a88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67F3854A99900A88,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_67f3854a99900a88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67f3854a99900a88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67f3854a99900a88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67f3854a99900a88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67f3854a99900a88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67f3854a99900a88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67f3854a99900a88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67f3854a99900a88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67f3854a99900a88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67f3854a99900a88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67f3854a99900a88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67f3854a99900a88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67f3854a99900a88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67f3854a99900a88)]
    fn reference_67f3854a99900a88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67f3854a99900a88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67f3864a99900c3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67F3864A99900C3B,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_67f3864a99900c3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67f3864a99900c3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67f3864a99900c3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67f3864a99900c3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67f3864a99900c3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67f3864a99900c3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67f3864a99900c3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67f3864a99900c3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67f3864a99900c3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67f3864a99900c3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67f3864a99900c3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67f3864a99900c3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67f3864a99900c3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67f3864a99900c3b)]
    fn rust_67f3864a99900c3b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67f3864a99900c3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67f3864a99900c3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67F3864A99900C3B,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_67f3864a99900c3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67f3864a99900c3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67f3864a99900c3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67f3864a99900c3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67f3864a99900c3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67f3864a99900c3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67f3864a99900c3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67f3864a99900c3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67f3864a99900c3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67f3864a99900c3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67f3864a99900c3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67f3864a99900c3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67f3864a99900c3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67f3864a99900c3b)]
    fn reference_67f3864a99900c3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67f3864a99900c3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67f38c4a9990166d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67F38C4A9990166D,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_67f38c4a9990166d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67f38c4a9990166d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67f38c4a9990166d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67f38c4a9990166d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67f38c4a9990166d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67f38c4a9990166d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67f38c4a9990166d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67f38c4a9990166d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67f38c4a9990166d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67f38c4a9990166d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67f38c4a9990166d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67f38c4a9990166d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67f38c4a9990166d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67f38c4a9990166d)]
    fn rust_67f38c4a9990166d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67f38c4a9990166d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67f38c4a9990166d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67F38C4A9990166D,
        GROUP_NAME,
        "count_rust_hbbtv_1_1_1_67f38c4a9990166d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67f38c4a9990166d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67f38c4a9990166d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67f38c4a9990166d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67f38c4a9990166d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67f38c4a9990166d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67f38c4a9990166d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67f38c4a9990166d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67f38c4a9990166d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67f38c4a9990166d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67f38c4a9990166d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67f38c4a9990166d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67f38c4a9990166d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67f38c4a9990166d)]
    fn reference_67f38c4a9990166d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67f38c4a9990166d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81970bab9514791d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_81970BAB9514791D, GROUP_NAME, "count_rust_src_81970bab9514791d")]
    #[bench::empty(args = (0usize), setup = setup_rust_81970bab9514791d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81970bab9514791d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81970bab9514791d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81970bab9514791d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81970bab9514791d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81970bab9514791d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81970bab9514791d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81970bab9514791d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81970bab9514791d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81970bab9514791d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81970bab9514791d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81970bab9514791d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81970bab9514791d)]
    fn rust_81970bab9514791d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81970bab9514791d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81970bab9514791d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81970BAB9514791D,
        GROUP_NAME,
        "count_rust_src_81970bab9514791d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81970bab9514791d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81970bab9514791d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81970bab9514791d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81970bab9514791d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81970bab9514791d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81970bab9514791d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81970bab9514791d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81970bab9514791d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81970bab9514791d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81970bab9514791d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81970bab9514791d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81970bab9514791d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81970bab9514791d)]
    fn reference_81970bab9514791d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81970bab9514791d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe2d0891e5509080(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE2D0891E5509080,
        GROUP_NAME,
        "count_rust_pp_oo_ww_ee_fe2d0891e5509080"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe2d0891e5509080)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe2d0891e5509080)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe2d0891e5509080)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe2d0891e5509080)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe2d0891e5509080)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe2d0891e5509080)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe2d0891e5509080)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe2d0891e5509080)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe2d0891e5509080)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe2d0891e5509080)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe2d0891e5509080)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe2d0891e5509080)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe2d0891e5509080)]
    fn rust_fe2d0891e5509080(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe2d0891e5509080"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe2d0891e5509080(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE2D0891E5509080,
        GROUP_NAME,
        "count_rust_pp_oo_ww_ee_fe2d0891e5509080"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe2d0891e5509080)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe2d0891e5509080)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe2d0891e5509080)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe2d0891e5509080)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe2d0891e5509080)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe2d0891e5509080)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe2d0891e5509080)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe2d0891e5509080)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe2d0891e5509080)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe2d0891e5509080)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe2d0891e5509080)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe2d0891e5509080)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe2d0891e5509080)]
    fn reference_fe2d0891e5509080(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe2d0891e5509080"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5946b365ab0cfe5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5946B365AB0CFE5,
        GROUP_NAME,
        "count_rust_head_1_6_s_f5946b365ab0cfe5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5946b365ab0cfe5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5946b365ab0cfe5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5946b365ab0cfe5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5946b365ab0cfe5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5946b365ab0cfe5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5946b365ab0cfe5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5946b365ab0cfe5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5946b365ab0cfe5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5946b365ab0cfe5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5946b365ab0cfe5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5946b365ab0cfe5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5946b365ab0cfe5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5946b365ab0cfe5)]
    fn rust_f5946b365ab0cfe5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5946b365ab0cfe5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5946b365ab0cfe5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5946B365AB0CFE5,
        GROUP_NAME,
        "count_rust_head_1_6_s_f5946b365ab0cfe5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5946b365ab0cfe5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5946b365ab0cfe5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5946b365ab0cfe5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5946b365ab0cfe5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5946b365ab0cfe5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5946b365ab0cfe5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5946b365ab0cfe5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5946b365ab0cfe5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5946b365ab0cfe5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5946b365ab0cfe5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5946b365ab0cfe5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5946b365ab0cfe5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5946b365ab0cfe5)]
    fn reference_f5946b365ab0cfe5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5946b365ab0cfe5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d7f94526f65162f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D7F94526F65162F,
        GROUP_NAME,
        "count_rust_defaultvalue_7d7f94526f65162f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d7f94526f65162f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d7f94526f65162f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d7f94526f65162f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d7f94526f65162f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d7f94526f65162f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d7f94526f65162f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d7f94526f65162f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d7f94526f65162f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d7f94526f65162f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d7f94526f65162f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d7f94526f65162f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d7f94526f65162f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d7f94526f65162f)]
    fn rust_7d7f94526f65162f(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d7f94526f65162f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d7f94526f65162f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D7F94526F65162F,
        GROUP_NAME,
        "count_rust_defaultvalue_7d7f94526f65162f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d7f94526f65162f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d7f94526f65162f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d7f94526f65162f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d7f94526f65162f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d7f94526f65162f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d7f94526f65162f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d7f94526f65162f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d7f94526f65162f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d7f94526f65162f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d7f94526f65162f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d7f94526f65162f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d7f94526f65162f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d7f94526f65162f)]
    fn reference_7d7f94526f65162f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d7f94526f65162f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74f06a6a468d712e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74F06A6A468D712E,
        GROUP_NAME,
        "count_rust_data_text_html_sa_74f06a6a468d712e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74f06a6a468d712e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74f06a6a468d712e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74f06a6a468d712e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74f06a6a468d712e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74f06a6a468d712e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74f06a6a468d712e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74f06a6a468d712e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74f06a6a468d712e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74f06a6a468d712e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74f06a6a468d712e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74f06a6a468d712e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74f06a6a468d712e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74f06a6a468d712e)]
    fn rust_74f06a6a468d712e(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74f06a6a468d712e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74f06a6a468d712e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74F06A6A468D712E,
        GROUP_NAME,
        "count_rust_data_text_html_sa_74f06a6a468d712e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74f06a6a468d712e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74f06a6a468d712e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74f06a6a468d712e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74f06a6a468d712e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74f06a6a468d712e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74f06a6a468d712e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74f06a6a468d712e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74f06a6a468d712e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74f06a6a468d712e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74f06a6a468d712e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74f06a6a468d712e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74f06a6a468d712e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74f06a6a468d712e)]
    fn reference_74f06a6a468d712e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74f06a6a468d712e"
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
                criterion::BenchmarkId::new(NATIVE_9F3C7090BCC34436.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f3c7090bcc34436(regime);
                    bencher.iter(|| native_9f3c7090bcc34436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F3C7090BCC34436.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f3c7090bcc34436(regime);
                    bencher.iter(|| rust_9f3c7090bcc34436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F3C7090BCC34436.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f3c7090bcc34436(regime);
                    bencher.iter(|| reference_9f3c7090bcc34436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2E10197628F5C89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2e10197628f5c89(regime);
                    bencher.iter(|| rust_a2e10197628f5c89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2E10197628F5C89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2e10197628f5c89(regime);
                    bencher.iter(|| reference_a2e10197628f5c89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8D48317B89CDC85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8d48317b89cdc85(regime);
                    bencher.iter(|| rust_a8d48317b89cdc85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8D48317B89CDC85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8d48317b89cdc85(regime);
                    bencher.iter(|| reference_a8d48317b89cdc85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4D03F56CB4453C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4d03f56cb4453c5(regime);
                    bencher.iter(|| rust_b4d03f56cb4453c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4D03F56CB4453C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4d03f56cb4453c5(regime);
                    bencher.iter(|| reference_b4d03f56cb4453c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6780DDADD48C514.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6780ddadd48c514(regime);
                    bencher.iter(|| rust_e6780ddadd48c514(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6780DDADD48C514.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6780ddadd48c514(regime);
                    bencher.iter(|| reference_e6780ddadd48c514(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB7CE620746531B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb7ce620746531b6(regime);
                    bencher.iter(|| rust_eb7ce620746531b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB7CE620746531B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb7ce620746531b6(regime);
                    bencher.iter(|| reference_eb7ce620746531b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_352B336008D777F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_352b336008d777f7(regime);
                    bencher.iter(|| native_352b336008d777f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_352B336008D777F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_352b336008d777f7(regime);
                    bencher.iter(|| rust_352b336008d777f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_352B336008D777F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_352b336008d777f7(regime);
                    bencher.iter(|| reference_352b336008d777f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36C2748945F79218.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36c2748945f79218(regime);
                    bencher.iter(|| native_36c2748945f79218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36C2748945F79218.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36c2748945f79218(regime);
                    bencher.iter(|| rust_36c2748945f79218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36C2748945F79218.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36c2748945f79218(regime);
                    bencher.iter(|| reference_36c2748945f79218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_440D6E14F01834DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_440d6e14f01834dc(regime);
                    bencher.iter(|| native_440d6e14f01834dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_440D6E14F01834DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_440d6e14f01834dc(regime);
                    bencher.iter(|| rust_440d6e14f01834dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_440D6E14F01834DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_440d6e14f01834dc(regime);
                    bencher.iter(|| reference_440d6e14f01834dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9F77EC8CA2420D08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f77ec8ca2420d08(regime);
                    bencher.iter(|| native_9f77ec8ca2420d08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F77EC8CA2420D08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f77ec8ca2420d08(regime);
                    bencher.iter(|| rust_9f77ec8ca2420d08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F77EC8CA2420D08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f77ec8ca2420d08(regime);
                    bencher.iter(|| reference_9f77ec8ca2420d08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CCBE38ECBD2BB2EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ccbe38ecbd2bb2ea(regime);
                    bencher.iter(|| native_ccbe38ecbd2bb2ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCBE38ECBD2BB2EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccbe38ecbd2bb2ea(regime);
                    bencher.iter(|| rust_ccbe38ecbd2bb2ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCBE38ECBD2BB2EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccbe38ecbd2bb2ea(regime);
                    bencher.iter(|| reference_ccbe38ecbd2bb2ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F76F01B84B376CFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f76f01b84b376cfb(regime);
                    bencher.iter(|| native_f76f01b84b376cfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F76F01B84B376CFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f76f01b84b376cfb(regime);
                    bencher.iter(|| rust_f76f01b84b376cfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F76F01B84B376CFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f76f01b84b376cfb(regime);
                    bencher.iter(|| reference_f76f01b84b376cfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD860E21B565A930.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd860e21b565a930(regime);
                    bencher.iter(|| rust_cd860e21b565a930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD860E21B565A930.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd860e21b565a930(regime);
                    bencher.iter(|| reference_cd860e21b565a930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE56D03C45136982.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce56d03c45136982(regime);
                    bencher.iter(|| rust_ce56d03c45136982(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE56D03C45136982.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce56d03c45136982(regime);
                    bencher.iter(|| reference_ce56d03c45136982(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A5F4C655825A382.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a5f4c655825a382(regime);
                    bencher.iter(|| rust_8a5f4c655825a382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A5F4C655825A382.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a5f4c655825a382(regime);
                    bencher.iter(|| reference_8a5f4c655825a382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C74858A551CD2888.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c74858a551cd2888(regime);
                    bencher.iter(|| native_c74858a551cd2888(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C74858A551CD2888.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c74858a551cd2888(regime);
                    bencher.iter(|| rust_c74858a551cd2888(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C74858A551CD2888.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c74858a551cd2888(regime);
                    bencher.iter(|| reference_c74858a551cd2888(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1A119B6330C5780.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1a119b6330c5780(regime);
                    bencher.iter(|| native_b1a119b6330c5780(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1A119B6330C5780.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1a119b6330c5780(regime);
                    bencher.iter(|| rust_b1a119b6330c5780(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1A119B6330C5780.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1a119b6330c5780(regime);
                    bencher.iter(|| reference_b1a119b6330c5780(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6253707F15AB744E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6253707f15ab744e(regime);
                    bencher.iter(|| native_6253707f15ab744e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6253707F15AB744E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6253707f15ab744e(regime);
                    bencher.iter(|| rust_6253707f15ab744e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6253707F15AB744E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6253707f15ab744e(regime);
                    bencher.iter(|| reference_6253707f15ab744e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8773EDE7C977B00F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8773ede7c977b00f(regime);
                    bencher.iter(|| native_8773ede7c977b00f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8773EDE7C977B00F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8773ede7c977b00f(regime);
                    bencher.iter(|| rust_8773ede7c977b00f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8773EDE7C977B00F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8773ede7c977b00f(regime);
                    bencher.iter(|| reference_8773ede7c977b00f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53D27590228C4241.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53d27590228c4241(regime);
                    bencher.iter(|| native_53d27590228c4241(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53D27590228C4241.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53d27590228c4241(regime);
                    bencher.iter(|| rust_53d27590228c4241(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53D27590228C4241.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53d27590228c4241(regime);
                    bencher.iter(|| reference_53d27590228c4241(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E8D40D267DC303FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e8d40d267dc303fb(regime);
                    bencher.iter(|| native_e8d40d267dc303fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8D40D267DC303FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8d40d267dc303fb(regime);
                    bencher.iter(|| rust_e8d40d267dc303fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8D40D267DC303FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8d40d267dc303fb(regime);
                    bencher.iter(|| reference_e8d40d267dc303fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F091A8D297511E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f091a8d297511e2(regime);
                    bencher.iter(|| rust_1f091a8d297511e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F091A8D297511E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f091a8d297511e2(regime);
                    bencher.iter(|| reference_1f091a8d297511e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26C6B71E7484DD2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26c6b71e7484dd2b(regime);
                    bencher.iter(|| native_26c6b71e7484dd2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26C6B71E7484DD2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26c6b71e7484dd2b(regime);
                    bencher.iter(|| rust_26c6b71e7484dd2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26C6B71E7484DD2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26c6b71e7484dd2b(regime);
                    bencher.iter(|| reference_26c6b71e7484dd2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19F6B1294EF333BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19f6b1294ef333bc(regime);
                    bencher.iter(|| rust_19f6b1294ef333bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19F6B1294EF333BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19f6b1294ef333bc(regime);
                    bencher.iter(|| reference_19f6b1294ef333bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67F3854A99900A88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67f3854a99900a88(regime);
                    bencher.iter(|| rust_67f3854a99900a88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67F3854A99900A88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67f3854a99900a88(regime);
                    bencher.iter(|| reference_67f3854a99900a88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67F3864A99900C3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67f3864a99900c3b(regime);
                    bencher.iter(|| rust_67f3864a99900c3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67F3864A99900C3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67f3864a99900c3b(regime);
                    bencher.iter(|| reference_67f3864a99900c3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67F38C4A9990166D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67f38c4a9990166d(regime);
                    bencher.iter(|| rust_67f38c4a9990166d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67F38C4A9990166D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67f38c4a9990166d(regime);
                    bencher.iter(|| reference_67f38c4a9990166d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81970BAB9514791D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81970bab9514791d(regime);
                    bencher.iter(|| rust_81970bab9514791d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81970BAB9514791D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81970bab9514791d(regime);
                    bencher.iter(|| reference_81970bab9514791d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE2D0891E5509080.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe2d0891e5509080(regime);
                    bencher.iter(|| rust_fe2d0891e5509080(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE2D0891E5509080.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe2d0891e5509080(regime);
                    bencher.iter(|| reference_fe2d0891e5509080(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5946B365AB0CFE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5946b365ab0cfe5(regime);
                    bencher.iter(|| rust_f5946b365ab0cfe5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5946B365AB0CFE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5946b365ab0cfe5(regime);
                    bencher.iter(|| reference_f5946b365ab0cfe5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D7F94526F65162F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d7f94526f65162f(regime);
                    bencher.iter(|| rust_7d7f94526f65162f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D7F94526F65162F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d7f94526f65162f(regime);
                    bencher.iter(|| reference_7d7f94526f65162f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74F06A6A468D712E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74f06a6a468d712e(regime);
                    bencher.iter(|| rust_74f06a6a468d712e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74F06A6A468D712E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74f06a6a468d712e(regime);
                    bencher.iter(|| reference_74f06a6a468d712e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_9F3C7090BCC34436 , RUST_9F3C7090BCC34436 , REFERENCE_9F3C7090BCC34436 , RUST_A2E10197628F5C89 , REFERENCE_A2E10197628F5C89 , RUST_A8D48317B89CDC85 , REFERENCE_A8D48317B89CDC85 , RUST_B4D03F56CB4453C5 , REFERENCE_B4D03F56CB4453C5 , RUST_E6780DDADD48C514 , REFERENCE_E6780DDADD48C514 , RUST_EB7CE620746531B6 , REFERENCE_EB7CE620746531B6 , NATIVE_352B336008D777F7 , RUST_352B336008D777F7 , REFERENCE_352B336008D777F7 , NATIVE_36C2748945F79218 , RUST_36C2748945F79218 , REFERENCE_36C2748945F79218 , NATIVE_440D6E14F01834DC , RUST_440D6E14F01834DC , REFERENCE_440D6E14F01834DC , NATIVE_9F77EC8CA2420D08 , RUST_9F77EC8CA2420D08 , REFERENCE_9F77EC8CA2420D08 , NATIVE_CCBE38ECBD2BB2EA , RUST_CCBE38ECBD2BB2EA , REFERENCE_CCBE38ECBD2BB2EA , NATIVE_F76F01B84B376CFB , RUST_F76F01B84B376CFB , REFERENCE_F76F01B84B376CFB , RUST_CD860E21B565A930 , REFERENCE_CD860E21B565A930 , RUST_CE56D03C45136982 , REFERENCE_CE56D03C45136982 , RUST_8A5F4C655825A382 , REFERENCE_8A5F4C655825A382 , NATIVE_C74858A551CD2888 , RUST_C74858A551CD2888 , REFERENCE_C74858A551CD2888 , NATIVE_B1A119B6330C5780 , RUST_B1A119B6330C5780 , REFERENCE_B1A119B6330C5780 , NATIVE_6253707F15AB744E , RUST_6253707F15AB744E , REFERENCE_6253707F15AB744E , NATIVE_8773EDE7C977B00F , RUST_8773EDE7C977B00F , REFERENCE_8773EDE7C977B00F , NATIVE_53D27590228C4241 , RUST_53D27590228C4241 , REFERENCE_53D27590228C4241 , NATIVE_E8D40D267DC303FB , RUST_E8D40D267DC303FB , REFERENCE_E8D40D267DC303FB , RUST_1F091A8D297511E2 , REFERENCE_1F091A8D297511E2 , NATIVE_26C6B71E7484DD2B , RUST_26C6B71E7484DD2B , REFERENCE_26C6B71E7484DD2B , RUST_19F6B1294EF333BC , REFERENCE_19F6B1294EF333BC , RUST_67F3854A99900A88 , REFERENCE_67F3854A99900A88 , RUST_67F3864A99900C3B , REFERENCE_67F3864A99900C3B , RUST_67F38C4A9990166D , REFERENCE_67F38C4A9990166D , RUST_81970BAB9514791D , REFERENCE_81970BAB9514791D , RUST_FE2D0891E5509080 , REFERENCE_FE2D0891E5509080 , RUST_F5946B365AB0CFE5 , REFERENCE_F5946B365AB0CFE5 , RUST_7D7F94526F65162F , REFERENCE_7D7F94526F65162F , RUST_74F06A6A468D712E , REFERENCE_74F06A6A468D712E] , } , } ,);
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
