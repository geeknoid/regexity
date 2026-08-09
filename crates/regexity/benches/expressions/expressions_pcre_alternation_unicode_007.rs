//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_007";
regexity::regex!(Native0, "\"((?:[^\"\\\\]|\\\\.)+)\"", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\"((?:[^\"\\\\]|\\\\.)+)\"", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "; Lenco ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "; Lenco ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "; PHICOMM ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "; PHICOMM ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "; Sony ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "; Sony ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\(([0-9]*)\\)\\s(from|to)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\(([0-9]*)\\)\\s(from|to)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "%(\\d*)(\\[[^\\]]+\\]|[cdeEfosux]{1})",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "%(\\d*)(\\[[^\\]]+\\]|[cdeEfosux]{1})",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\\"((?:\\\\.|[^\\\"])*)\\\"", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\\"((?:\\\\.|[^\\\"])*)\\\"", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, " (-?)(\"[^\"]+\"|[^\" ]+)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, " (-?)(\"[^\"]+\"|[^\" ]+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    " (Dar)(win)/(12).(\\d+).{0,100}\\((?:i386|x86_64)\\)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    " (Dar)(win)/(12).(\\d+).{0,100}\\((?:i386|x86_64)\\)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    " (Dar)(win)/(10).(\\d+).{0,100}\\((?:i386|x86_64)\\)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    " (Dar)(win)/(10).(\\d+).{0,100}\\((?:i386|x86_64)\\)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    " (Dar)(win)/(13).(\\d+).{0,100}\\((?:i386|x86_64)\\)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    " (Dar)(win)/(13).(\\d+).{0,100}\\((?:i386|x86_64)\\)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    " (Dar)(win)/(11).(\\d+).{0,100}\\((?:i386|x86_64)\\)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    " (Dar)(win)/(11).(\\d+).{0,100}\\((?:i386|x86_64)\\)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    " (Dar)(win)/(9).(\\d+).{0,100}\\((?:i386|x86_64|Power Macintosh)\\)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    " (Dar)(win)/(9).(\\d+).{0,100}\\((?:i386|x86_64|Power Macintosh)\\)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "ArcGIS\\.Runtime\\.(Qt)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "ArcGIS\\.Runtime\\.(Qt)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "; (BASE) (lutea|Lutea 2|Tab[^;]{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "; (BASE) (lutea|Lutea 2|Tab[^;]{0,200}?)(?: Build|\\) AppleWebKit)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)\\[(verbose|verb|vrb|vb|v)\\]",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(?i)\\[(verbose|verb|vrb|vb|v)\\]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "%([Pp]ublic|PUBLIC)%\\\\[A-Za-z0-9_\\-]{1,20}\\.[a-zA-Z0-9]{1,4}[^\\\\]",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "%([Pp]ublic|PUBLIC)%\\\\[A-Za-z0-9_\\-]{1,20}\\.[a-zA-Z0-9]{1,4}[^\\\\]",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "%([Pp]rogram[Dd]ata|PROGRAMDATA)%\\\\[A-Za-z0-9_\\-]{1,20}\\.[a-zA-Z0-9]{1,4}[^\\\\]",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "%([Pp]rogram[Dd]ata|PROGRAMDATA)%\\\\[A-Za-z0-9_\\-]{1,20}\\.[a-zA-Z0-9]{1,4}[^\\\\]",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "%([Aa]pp[Dd]ata|APPDATA)%\\\\[A-Za-z0-9_\\-]{1,20}\\.[a-zA-Z0-9]{1,4}[^\\\\]",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "%([Aa]pp[Dd]ata|APPDATA)%\\\\[A-Za-z0-9_\\-]{1,20}\\.[a-zA-Z0-9]{1,4}[^\\\\]",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, " (experimental::\\w+|\\w+) ", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, " (experimental::\\w+|\\w+) ", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "/(wp-admin/?.*|wp-login\\.php.*)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "/(wp-admin/?.*|wp-login\\.php.*)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "Version (3.1[6-9]|[4-9])", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "Version (3.1[6-9]|[4-9])", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "/((?:Ant-|)Nutch|[A-z]+[Bb]ot|[A-z]+[Ss]pider|Axtaris|fetchurl|Isara|ShopSalad|Tailsweep)[ \\-](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "/((?:Ant-|)Nutch|[A-z]+[Bb]ot|[A-z]+[Ss]pider|Axtaris|fetchurl|Isara|ShopSalad|Tailsweep)[ \\-](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "https://asciinema\\.org/a/(?<id>(?:\\d+|[A-Za-z0-9_-]+))",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "https://asciinema\\.org/a/(?<id>(?:\\d+|[A-Za-z0-9_-]+))",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\\\([^\\r\\n]|(?:\\r?\\n))", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\\\([^\\r\\n]|(?:\\r?\\n))", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "'([^'\\\\]|\\\\([^xuU]|[0-9]{2,3}|x[0-9A-Fa-f]{2,}|u[0-9A-Fa-f]{4}|U[0-9A-Fa-f]{8}))'",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "'([^'\\\\]|\\\\([^xuU]|[0-9]{2,3}|x[0-9A-Fa-f]{2,}|u[0-9A-Fa-f]{4}|U[0-9A-Fa-f]{8}))'",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\\\([^0-7]|[0-7]{1,3})", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\\\([^0-7]|[0-7]{1,3})", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "<(img|iframe)\\s[^>]+>", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "<(img|iframe)\\s[^>]+>", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "core(serviceshell|frameworkhost).exe",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "core(serviceshell|frameworkhost).exe",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "ms(seces|mpeng).exe", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "ms(seces|mpeng).exe", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "avast(ui|svc).exe", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "avast(ui|svc).exe", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "@(param|return) ([\\w\\|]+)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "@(param|return) ([\\w\\|]+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 262usize,
        id: "ae655c0b83b86fbd",
        pattern: "\"((?:[^\"\\\\]|\\\\.)+)\"",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/regen_perly.pl",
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
        index: 3770usize,
        id: "669f6a7df2e7250c",
        pattern: "; Lenco ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3771usize,
        id: "6b78d628c7fae55a",
        pattern: "; PHICOMM ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 3775usize,
        id: "ed51340d00a7c2ba",
        pattern: "; Sony ([^;/]{1,100}?)(?: Build|\\) AppleWebKit)",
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
        index: 6387usize,
        id: "32f7fdba7c2a2fc2",
        pattern: "\\(([0-9]*)\\)\\s(from|to)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/Log.php",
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
        index: 370usize,
        id: "efda0c89296f34d9",
        pattern: "%(\\d*)(\\[[^\\]]+\\]|[cdeEfosux]{1})",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/src/Type/Php/SscanfFunctionDynamicReturnTypeExtension.php",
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
        index: 6226usize,
        id: "19a35ef665ccf012",
        pattern: "\\\"((?:\\\\.|[^\\\"])*)\\\"",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
        index: 99usize,
        id: "863e69b9d21b6da1",
        pattern: " (-?)(\"[^\"]+\"|[^\" ]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/search/src/SearchQuery.php",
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
        index: 115usize,
        id: "0dca9bf45aa69630",
        pattern: " (Dar)(win)/(12).(\\d+).{0,100}\\((?:i386|x86_64)\\)",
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
        index: 113usize,
        id: "838afb8601dd1ffa",
        pattern: " (Dar)(win)/(10).(\\d+).{0,100}\\((?:i386|x86_64)\\)",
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
        index: 116usize,
        id: "eafb09dbfe8e4a5b",
        pattern: " (Dar)(win)/(13).(\\d+).{0,100}\\((?:i386|x86_64)\\)",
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
        index: 114usize,
        id: "fddffa1023c7658d",
        pattern: " (Dar)(win)/(11).(\\d+).{0,100}\\((?:i386|x86_64)\\)",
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
        index: 117usize,
        id: "cc9784d2198f5c0f",
        pattern: " (Dar)(win)/(9).(\\d+).{0,100}\\((?:i386|x86_64|Power Macintosh)\\)",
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
        index: 4636usize,
        id: "37995997ccc2f83a",
        pattern: "ArcGIS\\.Runtime\\.(Qt)\\.(\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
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
        index: 3742usize,
        id: "f79693d0ee398343",
        pattern: "; (BASE) (lutea|Lutea 2|Tab[^;]{0,200}?)(?: Build|\\) AppleWebKit)",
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
        index: 1491usize,
        id: "17e7e796f5476f46",
        pattern: "(?i)\\[(verbose|verb|vrb|vb|v)\\]",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/TerosTechnology/vscode-terosHDL/blob/504877a59819644f9c7ae204fbe88cc5854951e5/syntaxes/log.tmLanguage.json",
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
        index: 364usize,
        id: "caff32816e3a08c8",
        pattern: "%([Pp]ublic|PUBLIC)%\\\\[A-Za-z0-9_\\-]{1,20}\\.[a-zA-Z0-9]{1,4}[^\\\\]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_susp_indicators.yar",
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
        index: 363usize,
        id: "5adb165c2569d13a",
        pattern: "%([Pp]rogram[Dd]ata|PROGRAMDATA)%\\\\[A-Za-z0-9_\\-]{1,20}\\.[a-zA-Z0-9]{1,4}[^\\\\]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_susp_indicators.yar",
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
        index: 362usize,
        id: "8b9d1df525044155",
        pattern: "%([Aa]pp[Dd]ata|APPDATA)%\\\\[A-Za-z0-9_\\-]{1,20}\\.[a-zA-Z0-9]{1,4}[^\\\\]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_susp_indicators.yar",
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
        index: 131usize,
        id: "ce0803885295189c",
        pattern: " (experimental::\\w+|\\w+) ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/TestingAndDebugging/ProhibitNoWarnings.pm",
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
        index: 3584usize,
        id: "8308fedde7b4efcd",
        pattern: "/(wp-admin/?.*|wp-login\\.php.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/functions.php",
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
        index: 5230usize,
        id: "a3b39f14fc9607e4",
        pattern: "Version (3.1[6-9]|[4-9])",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/FPing.pm",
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
        index: 3564usize,
        id: "03f0ac8ef79002e7",
        pattern: "/((?:Ant-|)Nutch|[A-z]+[Bb]ot|[A-z]+[Ss]pider|Axtaris|fetchurl|Isara|ShopSalad|Tailsweep)[ \\-](\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 13388usize,
        id: "933b38d275b08c10",
        pattern: "https://asciinema\\.org/a/(?<id>(?:\\d+|[A-Za-z0-9_-]+))",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/asciinema_tag.rb",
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
        index: 7490usize,
        id: "057a26123190ccd7",
        pattern: "\\\\([^\\r\\n]|(?:\\r?\\n))",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/parser/slurp_support.rb",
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
        index: 469usize,
        id: "f95633d1d4de3a83",
        pattern: "'([^'\\\\]|\\\\([^xuU]|[0-9]{2,3}|x[0-9A-Fa-f]{2,}|u[0-9A-Fa-f]{4}|U[0-9A-Fa-f]{8}))'",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/INRIA/zelus/blob/5f6e4903103e136f52cdcefc13a9bdcff0f53abd/tools/zelus.tmLanguage.json",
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
        index: 7487usize,
        id: "03bf145d6f52f3dc",
        pattern: "\\\\([^0-7]|[0-7]{1,3})",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/gitweb/gitweb.perl",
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
        index: 4270usize,
        id: "ffd1e698d0df1bf3",
        pattern: "<(img|iframe)\\s[^>]+>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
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
        index: 13168usize,
        id: "2f2591d470151f24",
        pattern: "core(serviceshell|frameworkhost).exe",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 13564usize,
        id: "77f386d9358b9d48",
        pattern: "ms(seces|mpeng).exe",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 13095usize,
        id: "de6d1345d6e8126b",
        pattern: "avast(ui|svc).exe",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 4537usize,
        id: "7e485adebf9f3b78",
        pattern: "@(param|return) ([\\w\\|]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/build/controllers/PhpDocController.php",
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
    fn setup_native_ae655c0b83b86fbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE655C0B83B86FBD,
        GROUP_NAME,
        "count_pcre_pattern_ae655c0b83b86fbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae655c0b83b86fbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae655c0b83b86fbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae655c0b83b86fbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae655c0b83b86fbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae655c0b83b86fbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae655c0b83b86fbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae655c0b83b86fbd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae655c0b83b86fbd)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae655c0b83b86fbd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae655c0b83b86fbd)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae655c0b83b86fbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae655c0b83b86fbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae655c0b83b86fbd)]
    fn native_ae655c0b83b86fbd(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae655c0b83b86fbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae655c0b83b86fbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE655C0B83B86FBD,
        GROUP_NAME,
        "count_rust_pattern_ae655c0b83b86fbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae655c0b83b86fbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae655c0b83b86fbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae655c0b83b86fbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae655c0b83b86fbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae655c0b83b86fbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae655c0b83b86fbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae655c0b83b86fbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae655c0b83b86fbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae655c0b83b86fbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae655c0b83b86fbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae655c0b83b86fbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae655c0b83b86fbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae655c0b83b86fbd)]
    fn rust_ae655c0b83b86fbd(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae655c0b83b86fbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae655c0b83b86fbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE655C0B83B86FBD,
        GROUP_NAME,
        "count_rust_pattern_ae655c0b83b86fbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae655c0b83b86fbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae655c0b83b86fbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae655c0b83b86fbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae655c0b83b86fbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae655c0b83b86fbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae655c0b83b86fbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae655c0b83b86fbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae655c0b83b86fbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae655c0b83b86fbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae655c0b83b86fbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae655c0b83b86fbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae655c0b83b86fbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae655c0b83b86fbd)]
    fn reference_ae655c0b83b86fbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae655c0b83b86fbd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_669f6a7df2e7250c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_669F6A7DF2E7250C,
        GROUP_NAME,
        "count_pcre_lenco_1_100_build_669f6a7df2e7250c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_669f6a7df2e7250c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_669f6a7df2e7250c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_669f6a7df2e7250c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_669f6a7df2e7250c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_669f6a7df2e7250c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_669f6a7df2e7250c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_669f6a7df2e7250c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_669f6a7df2e7250c)]
    #[bench::space_run(args = (8usize), setup = setup_native_669f6a7df2e7250c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_669f6a7df2e7250c)]
    #[bench::alternating(args = (10usize), setup = setup_native_669f6a7df2e7250c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_669f6a7df2e7250c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_669f6a7df2e7250c)]
    fn native_669f6a7df2e7250c(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_669f6a7df2e7250c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_669f6a7df2e7250c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_669F6A7DF2E7250C,
        GROUP_NAME,
        "count_rust_lenco_1_100_build_669f6a7df2e7250c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_669f6a7df2e7250c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_669f6a7df2e7250c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_669f6a7df2e7250c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_669f6a7df2e7250c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_669f6a7df2e7250c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_669f6a7df2e7250c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_669f6a7df2e7250c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_669f6a7df2e7250c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_669f6a7df2e7250c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_669f6a7df2e7250c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_669f6a7df2e7250c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_669f6a7df2e7250c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_669f6a7df2e7250c)]
    fn rust_669f6a7df2e7250c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_669f6a7df2e7250c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_669f6a7df2e7250c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_669F6A7DF2E7250C,
        GROUP_NAME,
        "count_rust_lenco_1_100_build_669f6a7df2e7250c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_669f6a7df2e7250c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_669f6a7df2e7250c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_669f6a7df2e7250c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_669f6a7df2e7250c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_669f6a7df2e7250c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_669f6a7df2e7250c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_669f6a7df2e7250c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_669f6a7df2e7250c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_669f6a7df2e7250c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_669f6a7df2e7250c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_669f6a7df2e7250c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_669f6a7df2e7250c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_669f6a7df2e7250c)]
    fn reference_669f6a7df2e7250c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_669f6a7df2e7250c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6b78d628c7fae55a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6B78D628C7FAE55A,
        GROUP_NAME,
        "count_pcre_phicomm_1_100_build_6b78d628c7fae55a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6b78d628c7fae55a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6b78d628c7fae55a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6b78d628c7fae55a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6b78d628c7fae55a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6b78d628c7fae55a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6b78d628c7fae55a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6b78d628c7fae55a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6b78d628c7fae55a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6b78d628c7fae55a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6b78d628c7fae55a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6b78d628c7fae55a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6b78d628c7fae55a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6b78d628c7fae55a)]
    fn native_6b78d628c7fae55a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6b78d628c7fae55a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b78d628c7fae55a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B78D628C7FAE55A,
        GROUP_NAME,
        "count_rust_phicomm_1_100_build_6b78d628c7fae55a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b78d628c7fae55a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b78d628c7fae55a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b78d628c7fae55a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b78d628c7fae55a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b78d628c7fae55a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b78d628c7fae55a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b78d628c7fae55a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b78d628c7fae55a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b78d628c7fae55a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b78d628c7fae55a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b78d628c7fae55a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b78d628c7fae55a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b78d628c7fae55a)]
    fn rust_6b78d628c7fae55a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b78d628c7fae55a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b78d628c7fae55a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B78D628C7FAE55A,
        GROUP_NAME,
        "count_rust_phicomm_1_100_build_6b78d628c7fae55a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b78d628c7fae55a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b78d628c7fae55a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b78d628c7fae55a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b78d628c7fae55a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b78d628c7fae55a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b78d628c7fae55a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b78d628c7fae55a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b78d628c7fae55a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b78d628c7fae55a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b78d628c7fae55a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b78d628c7fae55a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b78d628c7fae55a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b78d628c7fae55a)]
    fn reference_6b78d628c7fae55a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b78d628c7fae55a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed51340d00a7c2ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED51340D00A7C2BA,
        GROUP_NAME,
        "count_pcre_sony_1_100_build_ed51340d00a7c2ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed51340d00a7c2ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed51340d00a7c2ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed51340d00a7c2ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed51340d00a7c2ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed51340d00a7c2ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed51340d00a7c2ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed51340d00a7c2ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed51340d00a7c2ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed51340d00a7c2ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed51340d00a7c2ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed51340d00a7c2ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed51340d00a7c2ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed51340d00a7c2ba)]
    fn native_ed51340d00a7c2ba(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed51340d00a7c2ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed51340d00a7c2ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED51340D00A7C2BA,
        GROUP_NAME,
        "count_rust_sony_1_100_build_ed51340d00a7c2ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed51340d00a7c2ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed51340d00a7c2ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed51340d00a7c2ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed51340d00a7c2ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed51340d00a7c2ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed51340d00a7c2ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed51340d00a7c2ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed51340d00a7c2ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed51340d00a7c2ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed51340d00a7c2ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed51340d00a7c2ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed51340d00a7c2ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed51340d00a7c2ba)]
    fn rust_ed51340d00a7c2ba(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed51340d00a7c2ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed51340d00a7c2ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED51340D00A7C2BA,
        GROUP_NAME,
        "count_rust_sony_1_100_build_ed51340d00a7c2ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed51340d00a7c2ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed51340d00a7c2ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed51340d00a7c2ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed51340d00a7c2ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed51340d00a7c2ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed51340d00a7c2ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed51340d00a7c2ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed51340d00a7c2ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed51340d00a7c2ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed51340d00a7c2ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed51340d00a7c2ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed51340d00a7c2ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed51340d00a7c2ba)]
    fn reference_ed51340d00a7c2ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed51340d00a7c2ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32f7fdba7c2a2fc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32F7FDBA7C2A2FC2,
        GROUP_NAME,
        "count_pcre_0_9_s_from_32f7fdba7c2a2fc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32f7fdba7c2a2fc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32f7fdba7c2a2fc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32f7fdba7c2a2fc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32f7fdba7c2a2fc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32f7fdba7c2a2fc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32f7fdba7c2a2fc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32f7fdba7c2a2fc2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32f7fdba7c2a2fc2)]
    #[bench::space_run(args = (8usize), setup = setup_native_32f7fdba7c2a2fc2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32f7fdba7c2a2fc2)]
    #[bench::alternating(args = (10usize), setup = setup_native_32f7fdba7c2a2fc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32f7fdba7c2a2fc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32f7fdba7c2a2fc2)]
    fn native_32f7fdba7c2a2fc2(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32f7fdba7c2a2fc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32f7fdba7c2a2fc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32F7FDBA7C2A2FC2,
        GROUP_NAME,
        "count_rust_0_9_s_from_32f7fdba7c2a2fc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32f7fdba7c2a2fc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32f7fdba7c2a2fc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32f7fdba7c2a2fc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32f7fdba7c2a2fc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32f7fdba7c2a2fc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32f7fdba7c2a2fc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32f7fdba7c2a2fc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32f7fdba7c2a2fc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32f7fdba7c2a2fc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32f7fdba7c2a2fc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32f7fdba7c2a2fc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32f7fdba7c2a2fc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32f7fdba7c2a2fc2)]
    fn rust_32f7fdba7c2a2fc2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32f7fdba7c2a2fc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32f7fdba7c2a2fc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32F7FDBA7C2A2FC2,
        GROUP_NAME,
        "count_rust_0_9_s_from_32f7fdba7c2a2fc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32f7fdba7c2a2fc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32f7fdba7c2a2fc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32f7fdba7c2a2fc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32f7fdba7c2a2fc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32f7fdba7c2a2fc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32f7fdba7c2a2fc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32f7fdba7c2a2fc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32f7fdba7c2a2fc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32f7fdba7c2a2fc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32f7fdba7c2a2fc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32f7fdba7c2a2fc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32f7fdba7c2a2fc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32f7fdba7c2a2fc2)]
    fn reference_32f7fdba7c2a2fc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32f7fdba7c2a2fc2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efda0c89296f34d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFDA0C89296F34D9,
        GROUP_NAME,
        "count_pcre_d_cdeefosux_1_efda0c89296f34d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_efda0c89296f34d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efda0c89296f34d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efda0c89296f34d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efda0c89296f34d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efda0c89296f34d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efda0c89296f34d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efda0c89296f34d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efda0c89296f34d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_efda0c89296f34d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efda0c89296f34d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_efda0c89296f34d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efda0c89296f34d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efda0c89296f34d9)]
    fn native_efda0c89296f34d9(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efda0c89296f34d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efda0c89296f34d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFDA0C89296F34D9,
        GROUP_NAME,
        "count_rust_d_cdeefosux_1_efda0c89296f34d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efda0c89296f34d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efda0c89296f34d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efda0c89296f34d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efda0c89296f34d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efda0c89296f34d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efda0c89296f34d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efda0c89296f34d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efda0c89296f34d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efda0c89296f34d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efda0c89296f34d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efda0c89296f34d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efda0c89296f34d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efda0c89296f34d9)]
    fn rust_efda0c89296f34d9(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efda0c89296f34d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efda0c89296f34d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFDA0C89296F34D9,
        GROUP_NAME,
        "count_rust_d_cdeefosux_1_efda0c89296f34d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efda0c89296f34d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efda0c89296f34d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efda0c89296f34d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efda0c89296f34d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efda0c89296f34d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efda0c89296f34d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efda0c89296f34d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efda0c89296f34d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efda0c89296f34d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efda0c89296f34d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efda0c89296f34d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efda0c89296f34d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efda0c89296f34d9)]
    fn reference_efda0c89296f34d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efda0c89296f34d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_19a35ef665ccf012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_19A35EF665CCF012,
        GROUP_NAME,
        "count_pcre_pattern_19a35ef665ccf012"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_19a35ef665ccf012)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_19a35ef665ccf012)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_19a35ef665ccf012)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_19a35ef665ccf012)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_19a35ef665ccf012)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_19a35ef665ccf012)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_19a35ef665ccf012)]
    #[bench::zero_run(args = (7usize), setup = setup_native_19a35ef665ccf012)]
    #[bench::space_run(args = (8usize), setup = setup_native_19a35ef665ccf012)]
    #[bench::newline_run(args = (9usize), setup = setup_native_19a35ef665ccf012)]
    #[bench::alternating(args = (10usize), setup = setup_native_19a35ef665ccf012)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_19a35ef665ccf012)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_19a35ef665ccf012)]
    fn native_19a35ef665ccf012(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_19a35ef665ccf012"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19a35ef665ccf012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19A35EF665CCF012,
        GROUP_NAME,
        "count_rust_pattern_19a35ef665ccf012"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19a35ef665ccf012)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19a35ef665ccf012)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19a35ef665ccf012)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19a35ef665ccf012)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19a35ef665ccf012)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19a35ef665ccf012)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19a35ef665ccf012)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19a35ef665ccf012)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19a35ef665ccf012)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19a35ef665ccf012)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19a35ef665ccf012)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19a35ef665ccf012)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19a35ef665ccf012)]
    fn rust_19a35ef665ccf012(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19a35ef665ccf012"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19a35ef665ccf012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19A35EF665CCF012,
        GROUP_NAME,
        "count_rust_pattern_19a35ef665ccf012"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19a35ef665ccf012)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19a35ef665ccf012)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19a35ef665ccf012)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19a35ef665ccf012)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19a35ef665ccf012)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19a35ef665ccf012)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19a35ef665ccf012)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19a35ef665ccf012)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19a35ef665ccf012)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19a35ef665ccf012)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19a35ef665ccf012)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19a35ef665ccf012)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19a35ef665ccf012)]
    fn reference_19a35ef665ccf012(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19a35ef665ccf012"
        );
        std::hint::black_box(result)
    }
    fn setup_native_863e69b9d21b6da1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_863E69B9D21B6DA1,
        GROUP_NAME,
        "count_pcre_pattern_863e69b9d21b6da1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_863e69b9d21b6da1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_863e69b9d21b6da1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_863e69b9d21b6da1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_863e69b9d21b6da1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_863e69b9d21b6da1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_863e69b9d21b6da1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_863e69b9d21b6da1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_863e69b9d21b6da1)]
    #[bench::space_run(args = (8usize), setup = setup_native_863e69b9d21b6da1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_863e69b9d21b6da1)]
    #[bench::alternating(args = (10usize), setup = setup_native_863e69b9d21b6da1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_863e69b9d21b6da1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_863e69b9d21b6da1)]
    fn native_863e69b9d21b6da1(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_863e69b9d21b6da1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_863e69b9d21b6da1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_863E69B9D21B6DA1,
        GROUP_NAME,
        "count_rust_pattern_863e69b9d21b6da1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_863e69b9d21b6da1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_863e69b9d21b6da1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_863e69b9d21b6da1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_863e69b9d21b6da1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_863e69b9d21b6da1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_863e69b9d21b6da1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_863e69b9d21b6da1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_863e69b9d21b6da1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_863e69b9d21b6da1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_863e69b9d21b6da1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_863e69b9d21b6da1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_863e69b9d21b6da1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_863e69b9d21b6da1)]
    fn rust_863e69b9d21b6da1(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_863e69b9d21b6da1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_863e69b9d21b6da1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_863E69B9D21B6DA1,
        GROUP_NAME,
        "count_rust_pattern_863e69b9d21b6da1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_863e69b9d21b6da1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_863e69b9d21b6da1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_863e69b9d21b6da1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_863e69b9d21b6da1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_863e69b9d21b6da1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_863e69b9d21b6da1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_863e69b9d21b6da1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_863e69b9d21b6da1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_863e69b9d21b6da1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_863e69b9d21b6da1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_863e69b9d21b6da1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_863e69b9d21b6da1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_863e69b9d21b6da1)]
    fn reference_863e69b9d21b6da1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_863e69b9d21b6da1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0dca9bf45aa69630(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0DCA9BF45AA69630,
        GROUP_NAME,
        "count_pcre_dar_win_12_d_0dca9bf45aa69630"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0dca9bf45aa69630)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0dca9bf45aa69630)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0dca9bf45aa69630)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0dca9bf45aa69630)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0dca9bf45aa69630)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0dca9bf45aa69630)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0dca9bf45aa69630)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0dca9bf45aa69630)]
    #[bench::space_run(args = (8usize), setup = setup_native_0dca9bf45aa69630)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0dca9bf45aa69630)]
    #[bench::alternating(args = (10usize), setup = setup_native_0dca9bf45aa69630)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0dca9bf45aa69630)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0dca9bf45aa69630)]
    fn native_0dca9bf45aa69630(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0dca9bf45aa69630"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0dca9bf45aa69630(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DCA9BF45AA69630,
        GROUP_NAME,
        "count_rust_dar_win_12_d_0dca9bf45aa69630"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0dca9bf45aa69630)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0dca9bf45aa69630)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0dca9bf45aa69630)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0dca9bf45aa69630)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0dca9bf45aa69630)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0dca9bf45aa69630)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0dca9bf45aa69630)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0dca9bf45aa69630)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0dca9bf45aa69630)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0dca9bf45aa69630)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0dca9bf45aa69630)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0dca9bf45aa69630)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0dca9bf45aa69630)]
    fn rust_0dca9bf45aa69630(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0dca9bf45aa69630"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0dca9bf45aa69630(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DCA9BF45AA69630,
        GROUP_NAME,
        "count_rust_dar_win_12_d_0dca9bf45aa69630"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0dca9bf45aa69630)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0dca9bf45aa69630)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0dca9bf45aa69630)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0dca9bf45aa69630)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0dca9bf45aa69630)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0dca9bf45aa69630)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0dca9bf45aa69630)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0dca9bf45aa69630)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0dca9bf45aa69630)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0dca9bf45aa69630)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0dca9bf45aa69630)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0dca9bf45aa69630)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0dca9bf45aa69630)]
    fn reference_0dca9bf45aa69630(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0dca9bf45aa69630"
        );
        std::hint::black_box(result)
    }
    fn setup_native_838afb8601dd1ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_838AFB8601DD1FFA,
        GROUP_NAME,
        "count_pcre_dar_win_10_d_838afb8601dd1ffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_838afb8601dd1ffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_838afb8601dd1ffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_838afb8601dd1ffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_838afb8601dd1ffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_838afb8601dd1ffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_838afb8601dd1ffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_838afb8601dd1ffa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_838afb8601dd1ffa)]
    #[bench::space_run(args = (8usize), setup = setup_native_838afb8601dd1ffa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_838afb8601dd1ffa)]
    #[bench::alternating(args = (10usize), setup = setup_native_838afb8601dd1ffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_838afb8601dd1ffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_838afb8601dd1ffa)]
    fn native_838afb8601dd1ffa(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_838afb8601dd1ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_838afb8601dd1ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_838AFB8601DD1FFA,
        GROUP_NAME,
        "count_rust_dar_win_10_d_838afb8601dd1ffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_838afb8601dd1ffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_838afb8601dd1ffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_838afb8601dd1ffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_838afb8601dd1ffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_838afb8601dd1ffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_838afb8601dd1ffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_838afb8601dd1ffa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_838afb8601dd1ffa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_838afb8601dd1ffa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_838afb8601dd1ffa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_838afb8601dd1ffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_838afb8601dd1ffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_838afb8601dd1ffa)]
    fn rust_838afb8601dd1ffa(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_838afb8601dd1ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_838afb8601dd1ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_838AFB8601DD1FFA,
        GROUP_NAME,
        "count_rust_dar_win_10_d_838afb8601dd1ffa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_838afb8601dd1ffa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_838afb8601dd1ffa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_838afb8601dd1ffa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_838afb8601dd1ffa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_838afb8601dd1ffa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_838afb8601dd1ffa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_838afb8601dd1ffa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_838afb8601dd1ffa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_838afb8601dd1ffa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_838afb8601dd1ffa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_838afb8601dd1ffa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_838afb8601dd1ffa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_838afb8601dd1ffa)]
    fn reference_838afb8601dd1ffa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_838afb8601dd1ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eafb09dbfe8e4a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAFB09DBFE8E4A5B,
        GROUP_NAME,
        "count_pcre_dar_win_13_d_eafb09dbfe8e4a5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eafb09dbfe8e4a5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eafb09dbfe8e4a5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eafb09dbfe8e4a5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eafb09dbfe8e4a5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eafb09dbfe8e4a5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eafb09dbfe8e4a5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eafb09dbfe8e4a5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eafb09dbfe8e4a5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_eafb09dbfe8e4a5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eafb09dbfe8e4a5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_eafb09dbfe8e4a5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eafb09dbfe8e4a5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eafb09dbfe8e4a5b)]
    fn native_eafb09dbfe8e4a5b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eafb09dbfe8e4a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eafb09dbfe8e4a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAFB09DBFE8E4A5B,
        GROUP_NAME,
        "count_rust_dar_win_13_d_eafb09dbfe8e4a5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eafb09dbfe8e4a5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eafb09dbfe8e4a5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eafb09dbfe8e4a5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eafb09dbfe8e4a5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eafb09dbfe8e4a5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eafb09dbfe8e4a5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eafb09dbfe8e4a5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eafb09dbfe8e4a5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eafb09dbfe8e4a5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eafb09dbfe8e4a5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eafb09dbfe8e4a5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eafb09dbfe8e4a5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eafb09dbfe8e4a5b)]
    fn rust_eafb09dbfe8e4a5b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eafb09dbfe8e4a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eafb09dbfe8e4a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAFB09DBFE8E4A5B,
        GROUP_NAME,
        "count_rust_dar_win_13_d_eafb09dbfe8e4a5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eafb09dbfe8e4a5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eafb09dbfe8e4a5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eafb09dbfe8e4a5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eafb09dbfe8e4a5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eafb09dbfe8e4a5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eafb09dbfe8e4a5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eafb09dbfe8e4a5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eafb09dbfe8e4a5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eafb09dbfe8e4a5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eafb09dbfe8e4a5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eafb09dbfe8e4a5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eafb09dbfe8e4a5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eafb09dbfe8e4a5b)]
    fn reference_eafb09dbfe8e4a5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eafb09dbfe8e4a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fddffa1023c7658d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FDDFFA1023C7658D,
        GROUP_NAME,
        "count_pcre_dar_win_11_d_fddffa1023c7658d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fddffa1023c7658d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fddffa1023c7658d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fddffa1023c7658d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fddffa1023c7658d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fddffa1023c7658d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fddffa1023c7658d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fddffa1023c7658d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fddffa1023c7658d)]
    #[bench::space_run(args = (8usize), setup = setup_native_fddffa1023c7658d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fddffa1023c7658d)]
    #[bench::alternating(args = (10usize), setup = setup_native_fddffa1023c7658d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fddffa1023c7658d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fddffa1023c7658d)]
    fn native_fddffa1023c7658d(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fddffa1023c7658d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fddffa1023c7658d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FDDFFA1023C7658D,
        GROUP_NAME,
        "count_rust_dar_win_11_d_fddffa1023c7658d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fddffa1023c7658d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fddffa1023c7658d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fddffa1023c7658d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fddffa1023c7658d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fddffa1023c7658d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fddffa1023c7658d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fddffa1023c7658d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fddffa1023c7658d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fddffa1023c7658d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fddffa1023c7658d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fddffa1023c7658d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fddffa1023c7658d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fddffa1023c7658d)]
    fn rust_fddffa1023c7658d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fddffa1023c7658d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fddffa1023c7658d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDDFFA1023C7658D,
        GROUP_NAME,
        "count_rust_dar_win_11_d_fddffa1023c7658d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fddffa1023c7658d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fddffa1023c7658d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fddffa1023c7658d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fddffa1023c7658d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fddffa1023c7658d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fddffa1023c7658d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fddffa1023c7658d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fddffa1023c7658d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fddffa1023c7658d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fddffa1023c7658d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fddffa1023c7658d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fddffa1023c7658d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fddffa1023c7658d)]
    fn reference_fddffa1023c7658d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fddffa1023c7658d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc9784d2198f5c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC9784D2198F5C0F,
        GROUP_NAME,
        "count_pcre_dar_win_9_d_cc9784d2198f5c0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc9784d2198f5c0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc9784d2198f5c0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc9784d2198f5c0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc9784d2198f5c0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc9784d2198f5c0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc9784d2198f5c0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc9784d2198f5c0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc9784d2198f5c0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc9784d2198f5c0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc9784d2198f5c0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc9784d2198f5c0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc9784d2198f5c0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc9784d2198f5c0f)]
    fn native_cc9784d2198f5c0f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc9784d2198f5c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc9784d2198f5c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC9784D2198F5C0F,
        GROUP_NAME,
        "count_rust_dar_win_9_d_cc9784d2198f5c0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc9784d2198f5c0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc9784d2198f5c0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc9784d2198f5c0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc9784d2198f5c0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc9784d2198f5c0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc9784d2198f5c0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc9784d2198f5c0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc9784d2198f5c0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc9784d2198f5c0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc9784d2198f5c0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc9784d2198f5c0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc9784d2198f5c0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc9784d2198f5c0f)]
    fn rust_cc9784d2198f5c0f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc9784d2198f5c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc9784d2198f5c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC9784D2198F5C0F,
        GROUP_NAME,
        "count_rust_dar_win_9_d_cc9784d2198f5c0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc9784d2198f5c0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc9784d2198f5c0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc9784d2198f5c0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc9784d2198f5c0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc9784d2198f5c0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc9784d2198f5c0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc9784d2198f5c0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc9784d2198f5c0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc9784d2198f5c0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc9784d2198f5c0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc9784d2198f5c0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc9784d2198f5c0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc9784d2198f5c0f)]
    fn reference_cc9784d2198f5c0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc9784d2198f5c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37995997ccc2f83a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37995997CCC2F83A,
        GROUP_NAME,
        "count_pcre_arcgis_runtime_qt_d_37995997ccc2f83a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37995997ccc2f83a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37995997ccc2f83a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37995997ccc2f83a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37995997ccc2f83a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37995997ccc2f83a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37995997ccc2f83a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37995997ccc2f83a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37995997ccc2f83a)]
    #[bench::space_run(args = (8usize), setup = setup_native_37995997ccc2f83a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37995997ccc2f83a)]
    #[bench::alternating(args = (10usize), setup = setup_native_37995997ccc2f83a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37995997ccc2f83a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37995997ccc2f83a)]
    fn native_37995997ccc2f83a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37995997ccc2f83a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37995997ccc2f83a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37995997CCC2F83A,
        GROUP_NAME,
        "count_rust_arcgis_runtime_qt_d_37995997ccc2f83a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37995997ccc2f83a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37995997ccc2f83a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37995997ccc2f83a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37995997ccc2f83a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37995997ccc2f83a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37995997ccc2f83a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37995997ccc2f83a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37995997ccc2f83a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37995997ccc2f83a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37995997ccc2f83a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37995997ccc2f83a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37995997ccc2f83a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37995997ccc2f83a)]
    fn rust_37995997ccc2f83a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37995997ccc2f83a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37995997ccc2f83a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37995997CCC2F83A,
        GROUP_NAME,
        "count_rust_arcgis_runtime_qt_d_37995997ccc2f83a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37995997ccc2f83a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37995997ccc2f83a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37995997ccc2f83a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37995997ccc2f83a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37995997ccc2f83a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37995997ccc2f83a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37995997ccc2f83a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37995997ccc2f83a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37995997ccc2f83a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37995997ccc2f83a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37995997ccc2f83a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37995997ccc2f83a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37995997ccc2f83a)]
    fn reference_37995997ccc2f83a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37995997ccc2f83a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f79693d0ee398343(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F79693D0EE398343,
        GROUP_NAME,
        "count_pcre_base_lutea_lutea_2_f79693d0ee398343"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f79693d0ee398343)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f79693d0ee398343)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f79693d0ee398343)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f79693d0ee398343)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f79693d0ee398343)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f79693d0ee398343)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f79693d0ee398343)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f79693d0ee398343)]
    #[bench::space_run(args = (8usize), setup = setup_native_f79693d0ee398343)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f79693d0ee398343)]
    #[bench::alternating(args = (10usize), setup = setup_native_f79693d0ee398343)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f79693d0ee398343)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f79693d0ee398343)]
    fn native_f79693d0ee398343(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f79693d0ee398343"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f79693d0ee398343(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F79693D0EE398343,
        GROUP_NAME,
        "count_rust_base_lutea_lutea_2_f79693d0ee398343"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f79693d0ee398343)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f79693d0ee398343)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f79693d0ee398343)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f79693d0ee398343)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f79693d0ee398343)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f79693d0ee398343)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f79693d0ee398343)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f79693d0ee398343)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f79693d0ee398343)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f79693d0ee398343)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f79693d0ee398343)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f79693d0ee398343)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f79693d0ee398343)]
    fn rust_f79693d0ee398343(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f79693d0ee398343"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f79693d0ee398343(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F79693D0EE398343,
        GROUP_NAME,
        "count_rust_base_lutea_lutea_2_f79693d0ee398343"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f79693d0ee398343)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f79693d0ee398343)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f79693d0ee398343)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f79693d0ee398343)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f79693d0ee398343)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f79693d0ee398343)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f79693d0ee398343)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f79693d0ee398343)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f79693d0ee398343)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f79693d0ee398343)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f79693d0ee398343)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f79693d0ee398343)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f79693d0ee398343)]
    fn reference_f79693d0ee398343(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f79693d0ee398343"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17e7e796f5476f46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17E7E796F5476F46,
        GROUP_NAME,
        "count_pcre_i_verbose_verb_vrb_17e7e796f5476f46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17e7e796f5476f46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17e7e796f5476f46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17e7e796f5476f46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17e7e796f5476f46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17e7e796f5476f46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17e7e796f5476f46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17e7e796f5476f46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17e7e796f5476f46)]
    #[bench::space_run(args = (8usize), setup = setup_native_17e7e796f5476f46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17e7e796f5476f46)]
    #[bench::alternating(args = (10usize), setup = setup_native_17e7e796f5476f46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17e7e796f5476f46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17e7e796f5476f46)]
    fn native_17e7e796f5476f46(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17e7e796f5476f46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17e7e796f5476f46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17E7E796F5476F46,
        GROUP_NAME,
        "count_rust_i_verbose_verb_vrb_17e7e796f5476f46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17e7e796f5476f46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17e7e796f5476f46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17e7e796f5476f46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17e7e796f5476f46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17e7e796f5476f46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17e7e796f5476f46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17e7e796f5476f46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17e7e796f5476f46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17e7e796f5476f46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17e7e796f5476f46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17e7e796f5476f46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17e7e796f5476f46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17e7e796f5476f46)]
    fn rust_17e7e796f5476f46(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17e7e796f5476f46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17e7e796f5476f46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17E7E796F5476F46,
        GROUP_NAME,
        "count_rust_i_verbose_verb_vrb_17e7e796f5476f46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17e7e796f5476f46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17e7e796f5476f46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17e7e796f5476f46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17e7e796f5476f46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17e7e796f5476f46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17e7e796f5476f46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17e7e796f5476f46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17e7e796f5476f46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17e7e796f5476f46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17e7e796f5476f46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17e7e796f5476f46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17e7e796f5476f46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17e7e796f5476f46)]
    fn reference_17e7e796f5476f46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17e7e796f5476f46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_caff32816e3a08c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CAFF32816E3A08C8,
        GROUP_NAME,
        "count_pcre_pp_ublic_public_a_caff32816e3a08c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_caff32816e3a08c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_caff32816e3a08c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_caff32816e3a08c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_caff32816e3a08c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_caff32816e3a08c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_caff32816e3a08c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_caff32816e3a08c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_caff32816e3a08c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_caff32816e3a08c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_caff32816e3a08c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_caff32816e3a08c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_caff32816e3a08c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_caff32816e3a08c8)]
    fn native_caff32816e3a08c8(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_caff32816e3a08c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_caff32816e3a08c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAFF32816E3A08C8,
        GROUP_NAME,
        "count_rust_pp_ublic_public_a_caff32816e3a08c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_caff32816e3a08c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_caff32816e3a08c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_caff32816e3a08c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_caff32816e3a08c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_caff32816e3a08c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_caff32816e3a08c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_caff32816e3a08c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_caff32816e3a08c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_caff32816e3a08c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_caff32816e3a08c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_caff32816e3a08c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_caff32816e3a08c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_caff32816e3a08c8)]
    fn rust_caff32816e3a08c8(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_caff32816e3a08c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_caff32816e3a08c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAFF32816E3A08C8,
        GROUP_NAME,
        "count_rust_pp_ublic_public_a_caff32816e3a08c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_caff32816e3a08c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_caff32816e3a08c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_caff32816e3a08c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_caff32816e3a08c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_caff32816e3a08c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_caff32816e3a08c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_caff32816e3a08c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_caff32816e3a08c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_caff32816e3a08c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_caff32816e3a08c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_caff32816e3a08c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_caff32816e3a08c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_caff32816e3a08c8)]
    fn reference_caff32816e3a08c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_caff32816e3a08c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5adb165c2569d13a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5ADB165C2569D13A,
        GROUP_NAME,
        "count_pcre_pp_rogram_dd_ata_5adb165c2569d13a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5adb165c2569d13a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5adb165c2569d13a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5adb165c2569d13a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5adb165c2569d13a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5adb165c2569d13a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5adb165c2569d13a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5adb165c2569d13a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5adb165c2569d13a)]
    #[bench::space_run(args = (8usize), setup = setup_native_5adb165c2569d13a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5adb165c2569d13a)]
    #[bench::alternating(args = (10usize), setup = setup_native_5adb165c2569d13a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5adb165c2569d13a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5adb165c2569d13a)]
    fn native_5adb165c2569d13a(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5adb165c2569d13a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5adb165c2569d13a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5ADB165C2569D13A,
        GROUP_NAME,
        "count_rust_pp_rogram_dd_ata_5adb165c2569d13a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5adb165c2569d13a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5adb165c2569d13a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5adb165c2569d13a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5adb165c2569d13a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5adb165c2569d13a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5adb165c2569d13a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5adb165c2569d13a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5adb165c2569d13a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5adb165c2569d13a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5adb165c2569d13a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5adb165c2569d13a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5adb165c2569d13a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5adb165c2569d13a)]
    fn rust_5adb165c2569d13a(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5adb165c2569d13a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5adb165c2569d13a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5ADB165C2569D13A,
        GROUP_NAME,
        "count_rust_pp_rogram_dd_ata_5adb165c2569d13a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5adb165c2569d13a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5adb165c2569d13a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5adb165c2569d13a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5adb165c2569d13a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5adb165c2569d13a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5adb165c2569d13a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5adb165c2569d13a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5adb165c2569d13a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5adb165c2569d13a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5adb165c2569d13a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5adb165c2569d13a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5adb165c2569d13a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5adb165c2569d13a)]
    fn reference_5adb165c2569d13a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5adb165c2569d13a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b9d1df525044155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B9D1DF525044155,
        GROUP_NAME,
        "count_pcre_aa_pp_dd_ata_8b9d1df525044155"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b9d1df525044155)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b9d1df525044155)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b9d1df525044155)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b9d1df525044155)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b9d1df525044155)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b9d1df525044155)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b9d1df525044155)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b9d1df525044155)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b9d1df525044155)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b9d1df525044155)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b9d1df525044155)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b9d1df525044155)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b9d1df525044155)]
    fn native_8b9d1df525044155(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b9d1df525044155"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b9d1df525044155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B9D1DF525044155,
        GROUP_NAME,
        "count_rust_aa_pp_dd_ata_8b9d1df525044155"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b9d1df525044155)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b9d1df525044155)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b9d1df525044155)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b9d1df525044155)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b9d1df525044155)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b9d1df525044155)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b9d1df525044155)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b9d1df525044155)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b9d1df525044155)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b9d1df525044155)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b9d1df525044155)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b9d1df525044155)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b9d1df525044155)]
    fn rust_8b9d1df525044155(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b9d1df525044155"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b9d1df525044155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B9D1DF525044155,
        GROUP_NAME,
        "count_rust_aa_pp_dd_ata_8b9d1df525044155"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b9d1df525044155)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b9d1df525044155)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b9d1df525044155)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b9d1df525044155)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b9d1df525044155)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b9d1df525044155)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b9d1df525044155)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b9d1df525044155)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b9d1df525044155)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b9d1df525044155)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b9d1df525044155)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b9d1df525044155)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b9d1df525044155)]
    fn reference_8b9d1df525044155(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b9d1df525044155"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce0803885295189c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE0803885295189C,
        GROUP_NAME,
        "count_pcre_experimental_w_w_ce0803885295189c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce0803885295189c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce0803885295189c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce0803885295189c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce0803885295189c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce0803885295189c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce0803885295189c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce0803885295189c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce0803885295189c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce0803885295189c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce0803885295189c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce0803885295189c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce0803885295189c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce0803885295189c)]
    fn native_ce0803885295189c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce0803885295189c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce0803885295189c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE0803885295189C,
        GROUP_NAME,
        "count_rust_experimental_w_w_ce0803885295189c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce0803885295189c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce0803885295189c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce0803885295189c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce0803885295189c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce0803885295189c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce0803885295189c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce0803885295189c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce0803885295189c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce0803885295189c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce0803885295189c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce0803885295189c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce0803885295189c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce0803885295189c)]
    fn rust_ce0803885295189c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce0803885295189c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce0803885295189c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE0803885295189C,
        GROUP_NAME,
        "count_rust_experimental_w_w_ce0803885295189c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce0803885295189c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce0803885295189c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce0803885295189c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce0803885295189c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce0803885295189c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce0803885295189c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce0803885295189c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce0803885295189c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce0803885295189c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce0803885295189c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce0803885295189c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce0803885295189c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce0803885295189c)]
    fn reference_ce0803885295189c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce0803885295189c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8308fedde7b4efcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8308FEDDE7B4EFCD,
        GROUP_NAME,
        "count_rust_wp_admin_wp_login_8308fedde7b4efcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8308fedde7b4efcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8308fedde7b4efcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8308fedde7b4efcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8308fedde7b4efcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8308fedde7b4efcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8308fedde7b4efcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8308fedde7b4efcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8308fedde7b4efcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8308fedde7b4efcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8308fedde7b4efcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8308fedde7b4efcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8308fedde7b4efcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8308fedde7b4efcd)]
    fn rust_8308fedde7b4efcd(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8308fedde7b4efcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8308fedde7b4efcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8308FEDDE7B4EFCD,
        GROUP_NAME,
        "count_rust_wp_admin_wp_login_8308fedde7b4efcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8308fedde7b4efcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8308fedde7b4efcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8308fedde7b4efcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8308fedde7b4efcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8308fedde7b4efcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8308fedde7b4efcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8308fedde7b4efcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8308fedde7b4efcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8308fedde7b4efcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8308fedde7b4efcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8308fedde7b4efcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8308fedde7b4efcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8308fedde7b4efcd)]
    fn reference_8308fedde7b4efcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8308fedde7b4efcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3b39f14fc9607e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3B39F14FC9607E4,
        GROUP_NAME,
        "count_rust_version_3_1_6_a3b39f14fc9607e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3b39f14fc9607e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3b39f14fc9607e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3b39f14fc9607e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3b39f14fc9607e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3b39f14fc9607e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3b39f14fc9607e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3b39f14fc9607e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3b39f14fc9607e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3b39f14fc9607e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3b39f14fc9607e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3b39f14fc9607e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3b39f14fc9607e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3b39f14fc9607e4)]
    fn rust_a3b39f14fc9607e4(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3b39f14fc9607e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3b39f14fc9607e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3B39F14FC9607E4,
        GROUP_NAME,
        "count_rust_version_3_1_6_a3b39f14fc9607e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3b39f14fc9607e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3b39f14fc9607e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3b39f14fc9607e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3b39f14fc9607e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3b39f14fc9607e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3b39f14fc9607e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3b39f14fc9607e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3b39f14fc9607e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3b39f14fc9607e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3b39f14fc9607e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3b39f14fc9607e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3b39f14fc9607e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3b39f14fc9607e4)]
    fn reference_a3b39f14fc9607e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3b39f14fc9607e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03f0ac8ef79002e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03F0AC8EF79002E7,
        GROUP_NAME,
        "count_pcre_ant_nutch_a_z_03f0ac8ef79002e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03f0ac8ef79002e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03f0ac8ef79002e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03f0ac8ef79002e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03f0ac8ef79002e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03f0ac8ef79002e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03f0ac8ef79002e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03f0ac8ef79002e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03f0ac8ef79002e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_03f0ac8ef79002e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03f0ac8ef79002e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_03f0ac8ef79002e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03f0ac8ef79002e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03f0ac8ef79002e7)]
    fn native_03f0ac8ef79002e7(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03f0ac8ef79002e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03f0ac8ef79002e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03F0AC8EF79002E7,
        GROUP_NAME,
        "count_rust_ant_nutch_a_z_03f0ac8ef79002e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03f0ac8ef79002e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03f0ac8ef79002e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03f0ac8ef79002e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03f0ac8ef79002e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03f0ac8ef79002e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03f0ac8ef79002e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03f0ac8ef79002e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03f0ac8ef79002e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03f0ac8ef79002e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03f0ac8ef79002e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03f0ac8ef79002e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03f0ac8ef79002e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03f0ac8ef79002e7)]
    fn rust_03f0ac8ef79002e7(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03f0ac8ef79002e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03f0ac8ef79002e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03F0AC8EF79002E7,
        GROUP_NAME,
        "count_rust_ant_nutch_a_z_03f0ac8ef79002e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03f0ac8ef79002e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03f0ac8ef79002e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03f0ac8ef79002e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03f0ac8ef79002e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03f0ac8ef79002e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03f0ac8ef79002e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03f0ac8ef79002e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03f0ac8ef79002e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03f0ac8ef79002e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03f0ac8ef79002e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03f0ac8ef79002e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03f0ac8ef79002e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03f0ac8ef79002e7)]
    fn reference_03f0ac8ef79002e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03f0ac8ef79002e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_933b38d275b08c10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_933B38D275B08C10,
        GROUP_NAME,
        "count_pcre_https_asciinema_org_a_933b38d275b08c10"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_933b38d275b08c10)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_933b38d275b08c10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_933b38d275b08c10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_933b38d275b08c10)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_933b38d275b08c10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_933b38d275b08c10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_933b38d275b08c10)]
    #[bench::zero_run(args = (7usize), setup = setup_native_933b38d275b08c10)]
    #[bench::space_run(args = (8usize), setup = setup_native_933b38d275b08c10)]
    #[bench::newline_run(args = (9usize), setup = setup_native_933b38d275b08c10)]
    #[bench::alternating(args = (10usize), setup = setup_native_933b38d275b08c10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_933b38d275b08c10)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_933b38d275b08c10)]
    fn native_933b38d275b08c10(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_933b38d275b08c10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_933b38d275b08c10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_933B38D275B08C10,
        GROUP_NAME,
        "count_rust_https_asciinema_org_a_933b38d275b08c10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_933b38d275b08c10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_933b38d275b08c10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_933b38d275b08c10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_933b38d275b08c10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_933b38d275b08c10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_933b38d275b08c10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_933b38d275b08c10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_933b38d275b08c10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_933b38d275b08c10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_933b38d275b08c10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_933b38d275b08c10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_933b38d275b08c10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_933b38d275b08c10)]
    fn rust_933b38d275b08c10(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_933b38d275b08c10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_933b38d275b08c10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_933B38D275B08C10,
        GROUP_NAME,
        "count_rust_https_asciinema_org_a_933b38d275b08c10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_933b38d275b08c10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_933b38d275b08c10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_933b38d275b08c10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_933b38d275b08c10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_933b38d275b08c10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_933b38d275b08c10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_933b38d275b08c10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_933b38d275b08c10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_933b38d275b08c10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_933b38d275b08c10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_933b38d275b08c10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_933b38d275b08c10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_933b38d275b08c10)]
    fn reference_933b38d275b08c10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_933b38d275b08c10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_057a26123190ccd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_057A26123190CCD7,
        GROUP_NAME,
        "count_rust_r_n_r_n_057a26123190ccd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_057a26123190ccd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_057a26123190ccd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_057a26123190ccd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_057a26123190ccd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_057a26123190ccd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_057a26123190ccd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_057a26123190ccd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_057a26123190ccd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_057a26123190ccd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_057a26123190ccd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_057a26123190ccd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_057a26123190ccd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_057a26123190ccd7)]
    fn rust_057a26123190ccd7(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_057a26123190ccd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_057a26123190ccd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_057A26123190CCD7,
        GROUP_NAME,
        "count_rust_r_n_r_n_057a26123190ccd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_057a26123190ccd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_057a26123190ccd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_057a26123190ccd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_057a26123190ccd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_057a26123190ccd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_057a26123190ccd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_057a26123190ccd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_057a26123190ccd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_057a26123190ccd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_057a26123190ccd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_057a26123190ccd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_057a26123190ccd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_057a26123190ccd7)]
    fn reference_057a26123190ccd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_057a26123190ccd7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f95633d1d4de3a83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F95633D1D4DE3A83,
        GROUP_NAME,
        "count_pcre_xuu_0_9_2_f95633d1d4de3a83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f95633d1d4de3a83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f95633d1d4de3a83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f95633d1d4de3a83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f95633d1d4de3a83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f95633d1d4de3a83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f95633d1d4de3a83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f95633d1d4de3a83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f95633d1d4de3a83)]
    #[bench::space_run(args = (8usize), setup = setup_native_f95633d1d4de3a83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f95633d1d4de3a83)]
    #[bench::alternating(args = (10usize), setup = setup_native_f95633d1d4de3a83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f95633d1d4de3a83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f95633d1d4de3a83)]
    fn native_f95633d1d4de3a83(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f95633d1d4de3a83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f95633d1d4de3a83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F95633D1D4DE3A83,
        GROUP_NAME,
        "count_rust_xuu_0_9_2_f95633d1d4de3a83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f95633d1d4de3a83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f95633d1d4de3a83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f95633d1d4de3a83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f95633d1d4de3a83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f95633d1d4de3a83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f95633d1d4de3a83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f95633d1d4de3a83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f95633d1d4de3a83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f95633d1d4de3a83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f95633d1d4de3a83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f95633d1d4de3a83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f95633d1d4de3a83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f95633d1d4de3a83)]
    fn rust_f95633d1d4de3a83(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f95633d1d4de3a83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f95633d1d4de3a83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F95633D1D4DE3A83,
        GROUP_NAME,
        "count_rust_xuu_0_9_2_f95633d1d4de3a83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f95633d1d4de3a83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f95633d1d4de3a83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f95633d1d4de3a83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f95633d1d4de3a83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f95633d1d4de3a83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f95633d1d4de3a83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f95633d1d4de3a83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f95633d1d4de3a83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f95633d1d4de3a83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f95633d1d4de3a83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f95633d1d4de3a83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f95633d1d4de3a83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f95633d1d4de3a83)]
    fn reference_f95633d1d4de3a83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f95633d1d4de3a83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03bf145d6f52f3dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03BF145D6F52F3DC,
        GROUP_NAME,
        "count_pcre_0_7_0_7_03bf145d6f52f3dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03bf145d6f52f3dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03bf145d6f52f3dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03bf145d6f52f3dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03bf145d6f52f3dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03bf145d6f52f3dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03bf145d6f52f3dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03bf145d6f52f3dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03bf145d6f52f3dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_03bf145d6f52f3dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03bf145d6f52f3dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_03bf145d6f52f3dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03bf145d6f52f3dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03bf145d6f52f3dc)]
    fn native_03bf145d6f52f3dc(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03bf145d6f52f3dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03bf145d6f52f3dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03BF145D6F52F3DC,
        GROUP_NAME,
        "count_rust_0_7_0_7_03bf145d6f52f3dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03bf145d6f52f3dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03bf145d6f52f3dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03bf145d6f52f3dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03bf145d6f52f3dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03bf145d6f52f3dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03bf145d6f52f3dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03bf145d6f52f3dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03bf145d6f52f3dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03bf145d6f52f3dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03bf145d6f52f3dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03bf145d6f52f3dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03bf145d6f52f3dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03bf145d6f52f3dc)]
    fn rust_03bf145d6f52f3dc(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03bf145d6f52f3dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03bf145d6f52f3dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03BF145D6F52F3DC,
        GROUP_NAME,
        "count_rust_0_7_0_7_03bf145d6f52f3dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03bf145d6f52f3dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03bf145d6f52f3dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03bf145d6f52f3dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03bf145d6f52f3dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03bf145d6f52f3dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03bf145d6f52f3dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03bf145d6f52f3dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03bf145d6f52f3dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03bf145d6f52f3dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03bf145d6f52f3dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03bf145d6f52f3dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03bf145d6f52f3dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03bf145d6f52f3dc)]
    fn reference_03bf145d6f52f3dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03bf145d6f52f3dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffd1e698d0df1bf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFD1E698D0DF1BF3,
        GROUP_NAME,
        "count_rust_img_iframe_s_ffd1e698d0df1bf3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffd1e698d0df1bf3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffd1e698d0df1bf3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffd1e698d0df1bf3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffd1e698d0df1bf3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffd1e698d0df1bf3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffd1e698d0df1bf3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffd1e698d0df1bf3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffd1e698d0df1bf3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffd1e698d0df1bf3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffd1e698d0df1bf3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffd1e698d0df1bf3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffd1e698d0df1bf3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffd1e698d0df1bf3)]
    fn rust_ffd1e698d0df1bf3(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffd1e698d0df1bf3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffd1e698d0df1bf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFD1E698D0DF1BF3,
        GROUP_NAME,
        "count_rust_img_iframe_s_ffd1e698d0df1bf3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffd1e698d0df1bf3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffd1e698d0df1bf3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffd1e698d0df1bf3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffd1e698d0df1bf3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffd1e698d0df1bf3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffd1e698d0df1bf3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffd1e698d0df1bf3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffd1e698d0df1bf3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffd1e698d0df1bf3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffd1e698d0df1bf3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffd1e698d0df1bf3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffd1e698d0df1bf3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffd1e698d0df1bf3)]
    fn reference_ffd1e698d0df1bf3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffd1e698d0df1bf3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f2591d470151f24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F2591D470151F24,
        GROUP_NAME,
        "count_rust_core_serviceshell_frameworkh_2f2591d470151f24"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f2591d470151f24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f2591d470151f24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f2591d470151f24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f2591d470151f24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f2591d470151f24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f2591d470151f24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f2591d470151f24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f2591d470151f24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f2591d470151f24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f2591d470151f24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f2591d470151f24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f2591d470151f24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f2591d470151f24)]
    fn rust_2f2591d470151f24(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f2591d470151f24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f2591d470151f24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F2591D470151F24,
        GROUP_NAME,
        "count_rust_core_serviceshell_frameworkh_2f2591d470151f24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f2591d470151f24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f2591d470151f24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f2591d470151f24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f2591d470151f24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f2591d470151f24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f2591d470151f24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f2591d470151f24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f2591d470151f24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f2591d470151f24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f2591d470151f24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f2591d470151f24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f2591d470151f24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f2591d470151f24)]
    fn reference_2f2591d470151f24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f2591d470151f24"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77f386d9358b9d48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77F386D9358B9D48,
        GROUP_NAME,
        "count_rust_ms_seces_mpeng_exe_77f386d9358b9d48"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77f386d9358b9d48)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77f386d9358b9d48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77f386d9358b9d48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77f386d9358b9d48)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77f386d9358b9d48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77f386d9358b9d48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77f386d9358b9d48)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77f386d9358b9d48)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77f386d9358b9d48)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77f386d9358b9d48)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77f386d9358b9d48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77f386d9358b9d48)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77f386d9358b9d48)]
    fn rust_77f386d9358b9d48(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77f386d9358b9d48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77f386d9358b9d48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77F386D9358B9D48,
        GROUP_NAME,
        "count_rust_ms_seces_mpeng_exe_77f386d9358b9d48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77f386d9358b9d48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77f386d9358b9d48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77f386d9358b9d48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77f386d9358b9d48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77f386d9358b9d48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77f386d9358b9d48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77f386d9358b9d48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77f386d9358b9d48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77f386d9358b9d48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77f386d9358b9d48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77f386d9358b9d48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77f386d9358b9d48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77f386d9358b9d48)]
    fn reference_77f386d9358b9d48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77f386d9358b9d48"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de6d1345d6e8126b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE6D1345D6E8126B,
        GROUP_NAME,
        "count_rust_avast_ui_svc_exe_de6d1345d6e8126b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de6d1345d6e8126b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de6d1345d6e8126b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de6d1345d6e8126b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de6d1345d6e8126b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de6d1345d6e8126b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de6d1345d6e8126b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de6d1345d6e8126b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de6d1345d6e8126b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de6d1345d6e8126b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de6d1345d6e8126b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de6d1345d6e8126b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de6d1345d6e8126b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de6d1345d6e8126b)]
    fn rust_de6d1345d6e8126b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de6d1345d6e8126b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de6d1345d6e8126b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE6D1345D6E8126B,
        GROUP_NAME,
        "count_rust_avast_ui_svc_exe_de6d1345d6e8126b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de6d1345d6e8126b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de6d1345d6e8126b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de6d1345d6e8126b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de6d1345d6e8126b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de6d1345d6e8126b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de6d1345d6e8126b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de6d1345d6e8126b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de6d1345d6e8126b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de6d1345d6e8126b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de6d1345d6e8126b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de6d1345d6e8126b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de6d1345d6e8126b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de6d1345d6e8126b)]
    fn reference_de6d1345d6e8126b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de6d1345d6e8126b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e485adebf9f3b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E485ADEBF9F3B78,
        GROUP_NAME,
        "count_pcre_param_return_w_7e485adebf9f3b78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e485adebf9f3b78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e485adebf9f3b78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e485adebf9f3b78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e485adebf9f3b78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e485adebf9f3b78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e485adebf9f3b78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e485adebf9f3b78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e485adebf9f3b78)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e485adebf9f3b78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e485adebf9f3b78)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e485adebf9f3b78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e485adebf9f3b78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e485adebf9f3b78)]
    fn native_7e485adebf9f3b78(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e485adebf9f3b78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e485adebf9f3b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E485ADEBF9F3B78,
        GROUP_NAME,
        "count_rust_param_return_w_7e485adebf9f3b78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e485adebf9f3b78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e485adebf9f3b78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e485adebf9f3b78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e485adebf9f3b78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e485adebf9f3b78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e485adebf9f3b78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e485adebf9f3b78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e485adebf9f3b78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e485adebf9f3b78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e485adebf9f3b78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e485adebf9f3b78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e485adebf9f3b78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e485adebf9f3b78)]
    fn rust_7e485adebf9f3b78(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e485adebf9f3b78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e485adebf9f3b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E485ADEBF9F3B78,
        GROUP_NAME,
        "count_rust_param_return_w_7e485adebf9f3b78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e485adebf9f3b78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e485adebf9f3b78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e485adebf9f3b78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e485adebf9f3b78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e485adebf9f3b78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e485adebf9f3b78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e485adebf9f3b78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e485adebf9f3b78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e485adebf9f3b78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e485adebf9f3b78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e485adebf9f3b78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e485adebf9f3b78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e485adebf9f3b78)]
    fn reference_7e485adebf9f3b78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e485adebf9f3b78"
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
                criterion::BenchmarkId::new(NATIVE_AE655C0B83B86FBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae655c0b83b86fbd(regime);
                    bencher.iter(|| native_ae655c0b83b86fbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE655C0B83B86FBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae655c0b83b86fbd(regime);
                    bencher.iter(|| rust_ae655c0b83b86fbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE655C0B83B86FBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae655c0b83b86fbd(regime);
                    bencher.iter(|| reference_ae655c0b83b86fbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_669F6A7DF2E7250C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_669f6a7df2e7250c(regime);
                    bencher.iter(|| native_669f6a7df2e7250c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_669F6A7DF2E7250C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_669f6a7df2e7250c(regime);
                    bencher.iter(|| rust_669f6a7df2e7250c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_669F6A7DF2E7250C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_669f6a7df2e7250c(regime);
                    bencher.iter(|| reference_669f6a7df2e7250c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6B78D628C7FAE55A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6b78d628c7fae55a(regime);
                    bencher.iter(|| native_6b78d628c7fae55a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B78D628C7FAE55A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b78d628c7fae55a(regime);
                    bencher.iter(|| rust_6b78d628c7fae55a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B78D628C7FAE55A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b78d628c7fae55a(regime);
                    bencher.iter(|| reference_6b78d628c7fae55a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED51340D00A7C2BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed51340d00a7c2ba(regime);
                    bencher.iter(|| native_ed51340d00a7c2ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED51340D00A7C2BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed51340d00a7c2ba(regime);
                    bencher.iter(|| rust_ed51340d00a7c2ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED51340D00A7C2BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed51340d00a7c2ba(regime);
                    bencher.iter(|| reference_ed51340d00a7c2ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32F7FDBA7C2A2FC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32f7fdba7c2a2fc2(regime);
                    bencher.iter(|| native_32f7fdba7c2a2fc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32F7FDBA7C2A2FC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32f7fdba7c2a2fc2(regime);
                    bencher.iter(|| rust_32f7fdba7c2a2fc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32F7FDBA7C2A2FC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32f7fdba7c2a2fc2(regime);
                    bencher.iter(|| reference_32f7fdba7c2a2fc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFDA0C89296F34D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efda0c89296f34d9(regime);
                    bencher.iter(|| native_efda0c89296f34d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFDA0C89296F34D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efda0c89296f34d9(regime);
                    bencher.iter(|| rust_efda0c89296f34d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFDA0C89296F34D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efda0c89296f34d9(regime);
                    bencher.iter(|| reference_efda0c89296f34d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_19A35EF665CCF012.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_19a35ef665ccf012(regime);
                    bencher.iter(|| native_19a35ef665ccf012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19A35EF665CCF012.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19a35ef665ccf012(regime);
                    bencher.iter(|| rust_19a35ef665ccf012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19A35EF665CCF012.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19a35ef665ccf012(regime);
                    bencher.iter(|| reference_19a35ef665ccf012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_863E69B9D21B6DA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_863e69b9d21b6da1(regime);
                    bencher.iter(|| native_863e69b9d21b6da1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_863E69B9D21B6DA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_863e69b9d21b6da1(regime);
                    bencher.iter(|| rust_863e69b9d21b6da1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_863E69B9D21B6DA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_863e69b9d21b6da1(regime);
                    bencher.iter(|| reference_863e69b9d21b6da1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DCA9BF45AA69630.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0dca9bf45aa69630(regime);
                    bencher.iter(|| native_0dca9bf45aa69630(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DCA9BF45AA69630.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0dca9bf45aa69630(regime);
                    bencher.iter(|| rust_0dca9bf45aa69630(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DCA9BF45AA69630.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0dca9bf45aa69630(regime);
                    bencher.iter(|| reference_0dca9bf45aa69630(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_838AFB8601DD1FFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_838afb8601dd1ffa(regime);
                    bencher.iter(|| native_838afb8601dd1ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_838AFB8601DD1FFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_838afb8601dd1ffa(regime);
                    bencher.iter(|| rust_838afb8601dd1ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_838AFB8601DD1FFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_838afb8601dd1ffa(regime);
                    bencher.iter(|| reference_838afb8601dd1ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAFB09DBFE8E4A5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eafb09dbfe8e4a5b(regime);
                    bencher.iter(|| native_eafb09dbfe8e4a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAFB09DBFE8E4A5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eafb09dbfe8e4a5b(regime);
                    bencher.iter(|| rust_eafb09dbfe8e4a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAFB09DBFE8E4A5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eafb09dbfe8e4a5b(regime);
                    bencher.iter(|| reference_eafb09dbfe8e4a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FDDFFA1023C7658D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fddffa1023c7658d(regime);
                    bencher.iter(|| native_fddffa1023c7658d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDDFFA1023C7658D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fddffa1023c7658d(regime);
                    bencher.iter(|| rust_fddffa1023c7658d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDDFFA1023C7658D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fddffa1023c7658d(regime);
                    bencher.iter(|| reference_fddffa1023c7658d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC9784D2198F5C0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc9784d2198f5c0f(regime);
                    bencher.iter(|| native_cc9784d2198f5c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC9784D2198F5C0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc9784d2198f5c0f(regime);
                    bencher.iter(|| rust_cc9784d2198f5c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC9784D2198F5C0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc9784d2198f5c0f(regime);
                    bencher.iter(|| reference_cc9784d2198f5c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37995997CCC2F83A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37995997ccc2f83a(regime);
                    bencher.iter(|| native_37995997ccc2f83a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37995997CCC2F83A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37995997ccc2f83a(regime);
                    bencher.iter(|| rust_37995997ccc2f83a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37995997CCC2F83A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37995997ccc2f83a(regime);
                    bencher.iter(|| reference_37995997ccc2f83a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F79693D0EE398343.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f79693d0ee398343(regime);
                    bencher.iter(|| native_f79693d0ee398343(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F79693D0EE398343.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f79693d0ee398343(regime);
                    bencher.iter(|| rust_f79693d0ee398343(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F79693D0EE398343.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f79693d0ee398343(regime);
                    bencher.iter(|| reference_f79693d0ee398343(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17E7E796F5476F46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17e7e796f5476f46(regime);
                    bencher.iter(|| native_17e7e796f5476f46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17E7E796F5476F46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17e7e796f5476f46(regime);
                    bencher.iter(|| rust_17e7e796f5476f46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17E7E796F5476F46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17e7e796f5476f46(regime);
                    bencher.iter(|| reference_17e7e796f5476f46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CAFF32816E3A08C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_caff32816e3a08c8(regime);
                    bencher.iter(|| native_caff32816e3a08c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAFF32816E3A08C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_caff32816e3a08c8(regime);
                    bencher.iter(|| rust_caff32816e3a08c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAFF32816E3A08C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_caff32816e3a08c8(regime);
                    bencher.iter(|| reference_caff32816e3a08c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5ADB165C2569D13A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5adb165c2569d13a(regime);
                    bencher.iter(|| native_5adb165c2569d13a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5ADB165C2569D13A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5adb165c2569d13a(regime);
                    bencher.iter(|| rust_5adb165c2569d13a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5ADB165C2569D13A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5adb165c2569d13a(regime);
                    bencher.iter(|| reference_5adb165c2569d13a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B9D1DF525044155.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b9d1df525044155(regime);
                    bencher.iter(|| native_8b9d1df525044155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B9D1DF525044155.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b9d1df525044155(regime);
                    bencher.iter(|| rust_8b9d1df525044155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B9D1DF525044155.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b9d1df525044155(regime);
                    bencher.iter(|| reference_8b9d1df525044155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE0803885295189C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce0803885295189c(regime);
                    bencher.iter(|| native_ce0803885295189c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE0803885295189C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce0803885295189c(regime);
                    bencher.iter(|| rust_ce0803885295189c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE0803885295189C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce0803885295189c(regime);
                    bencher.iter(|| reference_ce0803885295189c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8308FEDDE7B4EFCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8308fedde7b4efcd(regime);
                    bencher.iter(|| rust_8308fedde7b4efcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8308FEDDE7B4EFCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8308fedde7b4efcd(regime);
                    bencher.iter(|| reference_8308fedde7b4efcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3B39F14FC9607E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3b39f14fc9607e4(regime);
                    bencher.iter(|| rust_a3b39f14fc9607e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3B39F14FC9607E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3b39f14fc9607e4(regime);
                    bencher.iter(|| reference_a3b39f14fc9607e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03F0AC8EF79002E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03f0ac8ef79002e7(regime);
                    bencher.iter(|| native_03f0ac8ef79002e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03F0AC8EF79002E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03f0ac8ef79002e7(regime);
                    bencher.iter(|| rust_03f0ac8ef79002e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03F0AC8EF79002E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03f0ac8ef79002e7(regime);
                    bencher.iter(|| reference_03f0ac8ef79002e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_933B38D275B08C10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_933b38d275b08c10(regime);
                    bencher.iter(|| native_933b38d275b08c10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_933B38D275B08C10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_933b38d275b08c10(regime);
                    bencher.iter(|| rust_933b38d275b08c10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_933B38D275B08C10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_933b38d275b08c10(regime);
                    bencher.iter(|| reference_933b38d275b08c10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_057A26123190CCD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_057a26123190ccd7(regime);
                    bencher.iter(|| rust_057a26123190ccd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_057A26123190CCD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_057a26123190ccd7(regime);
                    bencher.iter(|| reference_057a26123190ccd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F95633D1D4DE3A83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f95633d1d4de3a83(regime);
                    bencher.iter(|| native_f95633d1d4de3a83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F95633D1D4DE3A83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f95633d1d4de3a83(regime);
                    bencher.iter(|| rust_f95633d1d4de3a83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F95633D1D4DE3A83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f95633d1d4de3a83(regime);
                    bencher.iter(|| reference_f95633d1d4de3a83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03BF145D6F52F3DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03bf145d6f52f3dc(regime);
                    bencher.iter(|| native_03bf145d6f52f3dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03BF145D6F52F3DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03bf145d6f52f3dc(regime);
                    bencher.iter(|| rust_03bf145d6f52f3dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03BF145D6F52F3DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03bf145d6f52f3dc(regime);
                    bencher.iter(|| reference_03bf145d6f52f3dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFD1E698D0DF1BF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffd1e698d0df1bf3(regime);
                    bencher.iter(|| rust_ffd1e698d0df1bf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFD1E698D0DF1BF3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffd1e698d0df1bf3(regime);
                    bencher.iter(|| reference_ffd1e698d0df1bf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F2591D470151F24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f2591d470151f24(regime);
                    bencher.iter(|| rust_2f2591d470151f24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F2591D470151F24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f2591d470151f24(regime);
                    bencher.iter(|| reference_2f2591d470151f24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77F386D9358B9D48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77f386d9358b9d48(regime);
                    bencher.iter(|| rust_77f386d9358b9d48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77F386D9358B9D48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77f386d9358b9d48(regime);
                    bencher.iter(|| reference_77f386d9358b9d48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE6D1345D6E8126B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de6d1345d6e8126b(regime);
                    bencher.iter(|| rust_de6d1345d6e8126b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE6D1345D6E8126B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de6d1345d6e8126b(regime);
                    bencher.iter(|| reference_de6d1345d6e8126b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E485ADEBF9F3B78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e485adebf9f3b78(regime);
                    bencher.iter(|| native_7e485adebf9f3b78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E485ADEBF9F3B78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e485adebf9f3b78(regime);
                    bencher.iter(|| rust_7e485adebf9f3b78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E485ADEBF9F3B78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e485adebf9f3b78(regime);
                    bencher.iter(|| reference_7e485adebf9f3b78(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_AE655C0B83B86FBD , RUST_AE655C0B83B86FBD , REFERENCE_AE655C0B83B86FBD , NATIVE_669F6A7DF2E7250C , RUST_669F6A7DF2E7250C , REFERENCE_669F6A7DF2E7250C , NATIVE_6B78D628C7FAE55A , RUST_6B78D628C7FAE55A , REFERENCE_6B78D628C7FAE55A , NATIVE_ED51340D00A7C2BA , RUST_ED51340D00A7C2BA , REFERENCE_ED51340D00A7C2BA , NATIVE_32F7FDBA7C2A2FC2 , RUST_32F7FDBA7C2A2FC2 , REFERENCE_32F7FDBA7C2A2FC2 , NATIVE_EFDA0C89296F34D9 , RUST_EFDA0C89296F34D9 , REFERENCE_EFDA0C89296F34D9 , NATIVE_19A35EF665CCF012 , RUST_19A35EF665CCF012 , REFERENCE_19A35EF665CCF012 , NATIVE_863E69B9D21B6DA1 , RUST_863E69B9D21B6DA1 , REFERENCE_863E69B9D21B6DA1 , NATIVE_0DCA9BF45AA69630 , RUST_0DCA9BF45AA69630 , REFERENCE_0DCA9BF45AA69630 , NATIVE_838AFB8601DD1FFA , RUST_838AFB8601DD1FFA , REFERENCE_838AFB8601DD1FFA , NATIVE_EAFB09DBFE8E4A5B , RUST_EAFB09DBFE8E4A5B , REFERENCE_EAFB09DBFE8E4A5B , NATIVE_FDDFFA1023C7658D , RUST_FDDFFA1023C7658D , REFERENCE_FDDFFA1023C7658D , NATIVE_CC9784D2198F5C0F , RUST_CC9784D2198F5C0F , REFERENCE_CC9784D2198F5C0F , NATIVE_37995997CCC2F83A , RUST_37995997CCC2F83A , REFERENCE_37995997CCC2F83A , NATIVE_F79693D0EE398343 , RUST_F79693D0EE398343 , REFERENCE_F79693D0EE398343 , NATIVE_17E7E796F5476F46 , RUST_17E7E796F5476F46 , REFERENCE_17E7E796F5476F46 , NATIVE_CAFF32816E3A08C8 , RUST_CAFF32816E3A08C8 , REFERENCE_CAFF32816E3A08C8 , NATIVE_5ADB165C2569D13A , RUST_5ADB165C2569D13A , REFERENCE_5ADB165C2569D13A , NATIVE_8B9D1DF525044155 , RUST_8B9D1DF525044155 , REFERENCE_8B9D1DF525044155 , NATIVE_CE0803885295189C , RUST_CE0803885295189C , REFERENCE_CE0803885295189C , RUST_8308FEDDE7B4EFCD , REFERENCE_8308FEDDE7B4EFCD , RUST_A3B39F14FC9607E4 , REFERENCE_A3B39F14FC9607E4 , NATIVE_03F0AC8EF79002E7 , RUST_03F0AC8EF79002E7 , REFERENCE_03F0AC8EF79002E7 , NATIVE_933B38D275B08C10 , RUST_933B38D275B08C10 , REFERENCE_933B38D275B08C10 , RUST_057A26123190CCD7 , REFERENCE_057A26123190CCD7 , NATIVE_F95633D1D4DE3A83 , RUST_F95633D1D4DE3A83 , REFERENCE_F95633D1D4DE3A83 , NATIVE_03BF145D6F52F3DC , RUST_03BF145D6F52F3DC , REFERENCE_03BF145D6F52F3DC , RUST_FFD1E698D0DF1BF3 , REFERENCE_FFD1E698D0DF1BF3 , RUST_2F2591D470151F24 , REFERENCE_2F2591D470151F24 , RUST_77F386D9358B9D48 , REFERENCE_77F386D9358B9D48 , RUST_DE6D1345D6E8126B , REFERENCE_DE6D1345D6E8126B , NATIVE_7E485ADEBF9F3B78 , RUST_7E485ADEBF9F3B78 , REFERENCE_7E485ADEBF9F3B78] , } , } ,);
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
