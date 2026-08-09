//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_004";
regexity::regex!(
    Native0,
    "(musical_ly_)(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(musical_ly_)(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(Tenta/)(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(Tenta/)(\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\.)(\\d{1,3})", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\.)(\\d{1,3})", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(Konqueror/)(.*)(;)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(Konqueror/)(.*)(;)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(IEMobile)[ /](\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(IEMobile)[ /](\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(Tizen)[/ ](\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(Tizen)[/ ](\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(BREW)[ /](\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(BREW)[ /](\\d+)\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(ESPN)[%20| ]+Radio/(\\d+)\\.(\\d+)\\.(\\d+) CFNetwork",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(ESPN)[%20| ]+Radio/(\\d+)\\.(\\d+)\\.(\\d+) CFNetwork",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\\?=)\\s+(=\\?)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\?=)\\s+(=\\?)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(PlayBook).{1,200}RIM Tablet OS (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(PlayBook).{1,200}RIM Tablet OS (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(Symbian/3).{1,200}NokiaBrowser/7\\.4",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(Symbian/3).{1,200}NokiaBrowser/7\\.4",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(Symbian/3).{1,200}NokiaBrowser/7\\.3",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(Symbian/3).{1,200}NokiaBrowser/7\\.3",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(\\[)[^\\]]*(\\])", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(\\[)[^\\]]*(\\])", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(Nokia)[EN]?(\\d+)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(Nokia)[EN]?(\\d+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(Java)[/ ]?(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(Java)[/ ]?(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(Firefox).{0,200}Tablet browser (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(Firefox).{0,200}Tablet browser (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(Salesforce)(?:.)\\/(\\d+)\\.(\\d?)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(Salesforce)(?:.)\\/(\\d+)\\.(\\d?)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(FME)\\/(\\d+\\.\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(FME)\\/(\\d+\\.\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(reading message) ([^@]*@[^:]*):([0-9]*) of ([0-9]*) (.*)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(reading message) ([^@]*@[^:]*):([0-9]*) of ([0-9]*) (.*)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(AvantGo) (\\d+).(\\d+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(AvantGo) (\\d+).(\\d+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(OneBrowser)/(\\d+).(\\d+)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(OneBrowser)/(\\d+).(\\d+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(WebTV)/(\\d+).(\\d+)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(WebTV)/(\\d+).(\\d+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(Symphony) (\\d+).(\\d+)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(Symphony) (\\d+).(\\d+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(OPiOS)/(\\d+).(\\d+).(\\d+)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(OPiOS)/(\\d+).(\\d+).(\\d+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(Coast)/(\\d+).(\\d+).(\\d+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(Coast)/(\\d+).(\\d+).(\\d+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(TopBuzz)/(\\d+).(\\d+).(\\d+)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(TopBuzz)/(\\d+).(\\d+).(\\d+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(Navigator)/(\\d+)\\.(\\d+)([ab]\\d+)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(Navigator)/(\\d+)\\.(\\d+)([ab]\\d+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(Flock)/(\\d+)\\.(\\d+)(b\\d+?)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(Flock)/(\\d+)\\.(\\d+)(b\\d+?)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(Firefox)/(\\d+)\\.(\\d+)(b\\d+[a-z]*)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(Firefox)/(\\d+)\\.(\\d+)(b\\d+[a-z]*)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(Firefox)/(\\d+)\\.(\\d+)(a\\d+[a-z]*)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(Firefox)/(\\d+)\\.(\\d+)(a\\d+[a-z]*)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(Fennec)/(\\d+)\\.(\\d+)(pre)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(Fennec)/(\\d+)\\.(\\d+)(pre)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(SamsungBrowser)/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(SamsungBrowser)/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3151usize,
        id: "5ddc28a1f7c9d335",
        pattern: "(musical_ly_)(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2184usize,
        id: "a2a2fdd1f7f1ca17",
        pattern: "(Tenta/)(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2615usize,
        id: "b3558aad0783841f",
        pattern: "(\\.)(\\d{1,3})",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install.pm",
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
        index: 2002usize,
        id: "ae940fd8c6d2489e",
        pattern: "(Konqueror/)(.*)(;)",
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
        index: 1985usize,
        id: "103e2513e948af7f",
        pattern: "(IEMobile)[ /](\\d+)\\.(\\d+)",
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
        index: 2188usize,
        id: "bcb14e536462c18f",
        pattern: "(Tizen)[/ ](\\d+)\\.(\\d+)",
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
        index: 1845usize,
        id: "7d81ce35b1fe5023",
        pattern: "(BREW)[ /](\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1923usize,
        id: "2cb1367a37664bbb",
        pattern: "(ESPN)[%20| ]+Radio/(\\d+)\\.(\\d+)\\.(\\d+) CFNetwork",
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
        index: 2642usize,
        id: "b874e2884c06f017",
        pattern: "(\\?=)\\s+(=\\?)",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
        index: 2094usize,
        id: "2fe5d1dbe624b0ca",
        pattern: "(PlayBook).{1,200}RIM Tablet OS (\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2173usize,
        id: "e6d41f93a60cc828",
        pattern: "(Symbian/3).{1,200}NokiaBrowser/7\\.4",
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
        index: 2172usize,
        id: "e6d42693a60cd40d",
        pattern: "(Symbian/3).{1,200}NokiaBrowser/7\\.3",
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
        index: 2680usize,
        id: "1196db50e5921dda",
        pattern: "(\\[)[^\\]]*(\\])",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/asg017/sqlite-vec/blob/04d28bd21773981e2d266bbf6aa4efbd011eb4f6/site/sqlite.tmlanguage.json",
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
        index: 2048usize,
        id: "0c7bca1c3402638c",
        pattern: "(Nokia)[EN]?(\\d+)",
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
        index: 1994usize,
        id: "8a212b683dd48b54",
        pattern: "(Java)[/ ]?(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 1947usize,
        id: "d38f65e4df4172e9",
        pattern: "(Firefox).{0,200}Tablet browser (\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 2152usize,
        id: "51e9a3111721e45e",
        pattern: "(Salesforce)(?:.)\\/(\\d+)\\.(\\d?)",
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
        index: 1939usize,
        id: "a03287a843070886",
        pattern: "(FME)\\/(\\d+\\.\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 3176usize,
        id: "0144b735c425680c",
        pattern: "(reading message) ([^@]*@[^:]*):([0-9]*) of ([0-9]*) (.*)",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_fetchmail.c",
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
        index: 1839usize,
        id: "4867d8499c61a09c",
        pattern: "(AvantGo) (\\d+).(\\d+)",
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
        index: 2071usize,
        id: "79ccffd1850c9caf",
        pattern: "(OneBrowser)/(\\d+).(\\d+)",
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
        index: 2240usize,
        id: "b3ea9a9981f2cd31",
        pattern: "(WebTV)/(\\d+).(\\d+)",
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
        index: 2176usize,
        id: "c3191a75695505f3",
        pattern: "(Symphony) (\\d+).(\\d+)",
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
        index: 2063usize,
        id: "348cd9968aca615f",
        pattern: "(OPiOS)/(\\d+).(\\d+).(\\d+)",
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
        index: 1896usize,
        id: "5783a02e78604f0d",
        pattern: "(Coast)/(\\d+).(\\d+).(\\d+)",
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
        index: 2192usize,
        id: "f7c51150f00d0ac9",
        pattern: "(TopBuzz)/(\\d+).(\\d+).(\\d+)",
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
        index: 2042usize,
        id: "cab004de1d3f424f",
        pattern: "(Navigator)/(\\d+)\\.(\\d+)([ab]\\d+)",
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
        index: 1955usize,
        id: "112c599b61a537a9",
        pattern: "(Flock)/(\\d+)\\.(\\d+)(b\\d+?)",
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
        index: 1952usize,
        id: "576003e41fe9f8b4",
        pattern: "(Firefox)/(\\d+)\\.(\\d+)(b\\d+[a-z]*)",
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
        index: 1951usize,
        id: "e1f067723151f499",
        pattern: "(Firefox)/(\\d+)\\.(\\d+)(a\\d+[a-z]*)",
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
        index: 1943usize,
        id: "e9782d15b41e3d48",
        pattern: "(Fennec)/(\\d+)\\.(\\d+)(pre)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 2154usize,
        id: "045e1ccab75aba85",
        pattern: "(SamsungBrowser)/(\\d+)\\.(\\d+)",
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
    fn setup_native_5ddc28a1f7c9d335(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5DDC28A1F7C9D335,
        GROUP_NAME,
        "count_pcre_musical_ly_d_d_5ddc28a1f7c9d335"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ddc28a1f7c9d335)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ddc28a1f7c9d335)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ddc28a1f7c9d335)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ddc28a1f7c9d335)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ddc28a1f7c9d335)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ddc28a1f7c9d335)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ddc28a1f7c9d335)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ddc28a1f7c9d335)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ddc28a1f7c9d335)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ddc28a1f7c9d335)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ddc28a1f7c9d335)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ddc28a1f7c9d335)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ddc28a1f7c9d335)]
    fn native_5ddc28a1f7c9d335(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ddc28a1f7c9d335"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ddc28a1f7c9d335(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DDC28A1F7C9D335,
        GROUP_NAME,
        "count_rust_musical_ly_d_d_5ddc28a1f7c9d335"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ddc28a1f7c9d335)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ddc28a1f7c9d335)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ddc28a1f7c9d335)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ddc28a1f7c9d335)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ddc28a1f7c9d335)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ddc28a1f7c9d335)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ddc28a1f7c9d335)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ddc28a1f7c9d335)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ddc28a1f7c9d335)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ddc28a1f7c9d335)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ddc28a1f7c9d335)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ddc28a1f7c9d335)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ddc28a1f7c9d335)]
    fn rust_5ddc28a1f7c9d335(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ddc28a1f7c9d335"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ddc28a1f7c9d335(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DDC28A1F7C9D335,
        GROUP_NAME,
        "count_rust_musical_ly_d_d_5ddc28a1f7c9d335"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ddc28a1f7c9d335)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ddc28a1f7c9d335)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ddc28a1f7c9d335)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ddc28a1f7c9d335)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ddc28a1f7c9d335)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ddc28a1f7c9d335)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ddc28a1f7c9d335)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ddc28a1f7c9d335)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ddc28a1f7c9d335)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ddc28a1f7c9d335)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ddc28a1f7c9d335)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ddc28a1f7c9d335)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ddc28a1f7c9d335)]
    fn reference_5ddc28a1f7c9d335(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ddc28a1f7c9d335"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2a2fdd1f7f1ca17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2A2FDD1F7F1CA17,
        GROUP_NAME,
        "count_pcre_tenta_d_d_d_a2a2fdd1f7f1ca17"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2a2fdd1f7f1ca17)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2a2fdd1f7f1ca17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2a2fdd1f7f1ca17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2a2fdd1f7f1ca17)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2a2fdd1f7f1ca17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2a2fdd1f7f1ca17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2a2fdd1f7f1ca17)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2a2fdd1f7f1ca17)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2a2fdd1f7f1ca17)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2a2fdd1f7f1ca17)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2a2fdd1f7f1ca17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2a2fdd1f7f1ca17)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2a2fdd1f7f1ca17)]
    fn native_a2a2fdd1f7f1ca17(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2a2fdd1f7f1ca17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2a2fdd1f7f1ca17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2A2FDD1F7F1CA17,
        GROUP_NAME,
        "count_rust_tenta_d_d_d_a2a2fdd1f7f1ca17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2a2fdd1f7f1ca17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2a2fdd1f7f1ca17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2a2fdd1f7f1ca17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2a2fdd1f7f1ca17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2a2fdd1f7f1ca17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2a2fdd1f7f1ca17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2a2fdd1f7f1ca17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2a2fdd1f7f1ca17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2a2fdd1f7f1ca17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2a2fdd1f7f1ca17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2a2fdd1f7f1ca17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2a2fdd1f7f1ca17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2a2fdd1f7f1ca17)]
    fn rust_a2a2fdd1f7f1ca17(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2a2fdd1f7f1ca17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2a2fdd1f7f1ca17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2A2FDD1F7F1CA17,
        GROUP_NAME,
        "count_rust_tenta_d_d_d_a2a2fdd1f7f1ca17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2a2fdd1f7f1ca17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2a2fdd1f7f1ca17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2a2fdd1f7f1ca17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2a2fdd1f7f1ca17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2a2fdd1f7f1ca17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2a2fdd1f7f1ca17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2a2fdd1f7f1ca17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2a2fdd1f7f1ca17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2a2fdd1f7f1ca17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2a2fdd1f7f1ca17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2a2fdd1f7f1ca17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2a2fdd1f7f1ca17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2a2fdd1f7f1ca17)]
    fn reference_a2a2fdd1f7f1ca17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2a2fdd1f7f1ca17"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3558aad0783841f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3558AAD0783841F,
        GROUP_NAME,
        "count_pcre_d_1_3_b3558aad0783841f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3558aad0783841f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3558aad0783841f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3558aad0783841f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3558aad0783841f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3558aad0783841f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3558aad0783841f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3558aad0783841f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3558aad0783841f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3558aad0783841f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3558aad0783841f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3558aad0783841f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3558aad0783841f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3558aad0783841f)]
    fn native_b3558aad0783841f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3558aad0783841f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3558aad0783841f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B3558AAD0783841F, GROUP_NAME, "count_rust_d_1_3_b3558aad0783841f")]
    #[bench::empty(args = (0usize), setup = setup_rust_b3558aad0783841f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3558aad0783841f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3558aad0783841f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3558aad0783841f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3558aad0783841f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3558aad0783841f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3558aad0783841f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3558aad0783841f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3558aad0783841f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3558aad0783841f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3558aad0783841f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3558aad0783841f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3558aad0783841f)]
    fn rust_b3558aad0783841f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3558aad0783841f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3558aad0783841f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3558AAD0783841F,
        GROUP_NAME,
        "count_rust_d_1_3_b3558aad0783841f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3558aad0783841f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3558aad0783841f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3558aad0783841f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3558aad0783841f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3558aad0783841f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3558aad0783841f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3558aad0783841f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3558aad0783841f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3558aad0783841f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3558aad0783841f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3558aad0783841f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3558aad0783841f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3558aad0783841f)]
    fn reference_b3558aad0783841f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3558aad0783841f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae940fd8c6d2489e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE940FD8C6D2489E,
        GROUP_NAME,
        "count_rust_konqueror_ae940fd8c6d2489e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae940fd8c6d2489e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae940fd8c6d2489e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae940fd8c6d2489e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae940fd8c6d2489e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae940fd8c6d2489e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae940fd8c6d2489e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae940fd8c6d2489e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae940fd8c6d2489e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae940fd8c6d2489e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae940fd8c6d2489e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae940fd8c6d2489e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae940fd8c6d2489e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae940fd8c6d2489e)]
    fn rust_ae940fd8c6d2489e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae940fd8c6d2489e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae940fd8c6d2489e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE940FD8C6D2489E,
        GROUP_NAME,
        "count_rust_konqueror_ae940fd8c6d2489e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae940fd8c6d2489e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae940fd8c6d2489e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae940fd8c6d2489e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae940fd8c6d2489e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae940fd8c6d2489e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae940fd8c6d2489e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae940fd8c6d2489e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae940fd8c6d2489e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae940fd8c6d2489e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae940fd8c6d2489e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae940fd8c6d2489e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae940fd8c6d2489e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae940fd8c6d2489e)]
    fn reference_ae940fd8c6d2489e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae940fd8c6d2489e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_103e2513e948af7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_103E2513E948AF7F,
        GROUP_NAME,
        "count_pcre_iemobile_d_d_103e2513e948af7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_103e2513e948af7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_103e2513e948af7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_103e2513e948af7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_103e2513e948af7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_103e2513e948af7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_103e2513e948af7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_103e2513e948af7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_103e2513e948af7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_103e2513e948af7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_103e2513e948af7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_103e2513e948af7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_103e2513e948af7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_103e2513e948af7f)]
    fn native_103e2513e948af7f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_103e2513e948af7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_103e2513e948af7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_103E2513E948AF7F,
        GROUP_NAME,
        "count_rust_iemobile_d_d_103e2513e948af7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_103e2513e948af7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_103e2513e948af7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_103e2513e948af7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_103e2513e948af7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_103e2513e948af7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_103e2513e948af7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_103e2513e948af7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_103e2513e948af7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_103e2513e948af7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_103e2513e948af7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_103e2513e948af7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_103e2513e948af7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_103e2513e948af7f)]
    fn rust_103e2513e948af7f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_103e2513e948af7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_103e2513e948af7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_103E2513E948AF7F,
        GROUP_NAME,
        "count_rust_iemobile_d_d_103e2513e948af7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_103e2513e948af7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_103e2513e948af7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_103e2513e948af7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_103e2513e948af7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_103e2513e948af7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_103e2513e948af7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_103e2513e948af7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_103e2513e948af7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_103e2513e948af7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_103e2513e948af7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_103e2513e948af7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_103e2513e948af7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_103e2513e948af7f)]
    fn reference_103e2513e948af7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_103e2513e948af7f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bcb14e536462c18f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BCB14E536462C18F,
        GROUP_NAME,
        "count_pcre_tizen_d_d_bcb14e536462c18f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bcb14e536462c18f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bcb14e536462c18f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bcb14e536462c18f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bcb14e536462c18f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bcb14e536462c18f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bcb14e536462c18f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bcb14e536462c18f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bcb14e536462c18f)]
    #[bench::space_run(args = (8usize), setup = setup_native_bcb14e536462c18f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bcb14e536462c18f)]
    #[bench::alternating(args = (10usize), setup = setup_native_bcb14e536462c18f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bcb14e536462c18f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bcb14e536462c18f)]
    fn native_bcb14e536462c18f(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bcb14e536462c18f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcb14e536462c18f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCB14E536462C18F,
        GROUP_NAME,
        "count_rust_tizen_d_d_bcb14e536462c18f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcb14e536462c18f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcb14e536462c18f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcb14e536462c18f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcb14e536462c18f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcb14e536462c18f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcb14e536462c18f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcb14e536462c18f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcb14e536462c18f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcb14e536462c18f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcb14e536462c18f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcb14e536462c18f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcb14e536462c18f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcb14e536462c18f)]
    fn rust_bcb14e536462c18f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcb14e536462c18f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcb14e536462c18f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCB14E536462C18F,
        GROUP_NAME,
        "count_rust_tizen_d_d_bcb14e536462c18f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcb14e536462c18f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcb14e536462c18f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcb14e536462c18f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcb14e536462c18f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcb14e536462c18f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcb14e536462c18f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcb14e536462c18f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcb14e536462c18f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcb14e536462c18f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcb14e536462c18f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcb14e536462c18f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcb14e536462c18f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcb14e536462c18f)]
    fn reference_bcb14e536462c18f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcb14e536462c18f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d81ce35b1fe5023(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D81CE35B1FE5023,
        GROUP_NAME,
        "count_pcre_brew_d_d_d_7d81ce35b1fe5023"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d81ce35b1fe5023)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d81ce35b1fe5023)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d81ce35b1fe5023)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d81ce35b1fe5023)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d81ce35b1fe5023)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d81ce35b1fe5023)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d81ce35b1fe5023)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d81ce35b1fe5023)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d81ce35b1fe5023)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d81ce35b1fe5023)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d81ce35b1fe5023)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d81ce35b1fe5023)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d81ce35b1fe5023)]
    fn native_7d81ce35b1fe5023(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d81ce35b1fe5023"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d81ce35b1fe5023(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D81CE35B1FE5023,
        GROUP_NAME,
        "count_rust_brew_d_d_d_7d81ce35b1fe5023"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d81ce35b1fe5023)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d81ce35b1fe5023)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d81ce35b1fe5023)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d81ce35b1fe5023)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d81ce35b1fe5023)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d81ce35b1fe5023)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d81ce35b1fe5023)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d81ce35b1fe5023)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d81ce35b1fe5023)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d81ce35b1fe5023)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d81ce35b1fe5023)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d81ce35b1fe5023)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d81ce35b1fe5023)]
    fn rust_7d81ce35b1fe5023(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d81ce35b1fe5023"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d81ce35b1fe5023(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D81CE35B1FE5023,
        GROUP_NAME,
        "count_rust_brew_d_d_d_7d81ce35b1fe5023"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d81ce35b1fe5023)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d81ce35b1fe5023)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d81ce35b1fe5023)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d81ce35b1fe5023)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d81ce35b1fe5023)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d81ce35b1fe5023)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d81ce35b1fe5023)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d81ce35b1fe5023)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d81ce35b1fe5023)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d81ce35b1fe5023)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d81ce35b1fe5023)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d81ce35b1fe5023)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d81ce35b1fe5023)]
    fn reference_7d81ce35b1fe5023(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d81ce35b1fe5023"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2cb1367a37664bbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CB1367A37664BBB,
        GROUP_NAME,
        "count_pcre_espn_20_radio_d_2cb1367a37664bbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2cb1367a37664bbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2cb1367a37664bbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2cb1367a37664bbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2cb1367a37664bbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2cb1367a37664bbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2cb1367a37664bbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2cb1367a37664bbb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2cb1367a37664bbb)]
    #[bench::space_run(args = (8usize), setup = setup_native_2cb1367a37664bbb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2cb1367a37664bbb)]
    #[bench::alternating(args = (10usize), setup = setup_native_2cb1367a37664bbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2cb1367a37664bbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2cb1367a37664bbb)]
    fn native_2cb1367a37664bbb(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2cb1367a37664bbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cb1367a37664bbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CB1367A37664BBB,
        GROUP_NAME,
        "count_rust_espn_20_radio_d_2cb1367a37664bbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2cb1367a37664bbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cb1367a37664bbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cb1367a37664bbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cb1367a37664bbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cb1367a37664bbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cb1367a37664bbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cb1367a37664bbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cb1367a37664bbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cb1367a37664bbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cb1367a37664bbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cb1367a37664bbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cb1367a37664bbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cb1367a37664bbb)]
    fn rust_2cb1367a37664bbb(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cb1367a37664bbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cb1367a37664bbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CB1367A37664BBB,
        GROUP_NAME,
        "count_rust_espn_20_radio_d_2cb1367a37664bbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cb1367a37664bbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cb1367a37664bbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cb1367a37664bbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cb1367a37664bbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cb1367a37664bbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cb1367a37664bbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cb1367a37664bbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cb1367a37664bbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cb1367a37664bbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cb1367a37664bbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cb1367a37664bbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cb1367a37664bbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cb1367a37664bbb)]
    fn reference_2cb1367a37664bbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cb1367a37664bbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b874e2884c06f017(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B874E2884C06F017, GROUP_NAME, "count_rust_s_b874e2884c06f017")]
    #[bench::empty(args = (0usize), setup = setup_rust_b874e2884c06f017)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b874e2884c06f017)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b874e2884c06f017)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b874e2884c06f017)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b874e2884c06f017)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b874e2884c06f017)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b874e2884c06f017)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b874e2884c06f017)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b874e2884c06f017)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b874e2884c06f017)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b874e2884c06f017)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b874e2884c06f017)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b874e2884c06f017)]
    fn rust_b874e2884c06f017(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b874e2884c06f017"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b874e2884c06f017(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B874E2884C06F017,
        GROUP_NAME,
        "count_rust_s_b874e2884c06f017"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b874e2884c06f017)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b874e2884c06f017)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b874e2884c06f017)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b874e2884c06f017)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b874e2884c06f017)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b874e2884c06f017)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b874e2884c06f017)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b874e2884c06f017)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b874e2884c06f017)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b874e2884c06f017)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b874e2884c06f017)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b874e2884c06f017)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b874e2884c06f017)]
    fn reference_b874e2884c06f017(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b874e2884c06f017"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2fe5d1dbe624b0ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2FE5D1DBE624B0CA,
        GROUP_NAME,
        "count_pcre_playbook_1_200_rim_2fe5d1dbe624b0ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2fe5d1dbe624b0ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2fe5d1dbe624b0ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2fe5d1dbe624b0ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2fe5d1dbe624b0ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2fe5d1dbe624b0ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2fe5d1dbe624b0ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2fe5d1dbe624b0ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2fe5d1dbe624b0ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_2fe5d1dbe624b0ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2fe5d1dbe624b0ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_2fe5d1dbe624b0ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2fe5d1dbe624b0ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2fe5d1dbe624b0ca)]
    fn native_2fe5d1dbe624b0ca(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2fe5d1dbe624b0ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fe5d1dbe624b0ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FE5D1DBE624B0CA,
        GROUP_NAME,
        "count_rust_playbook_1_200_rim_2fe5d1dbe624b0ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fe5d1dbe624b0ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fe5d1dbe624b0ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fe5d1dbe624b0ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fe5d1dbe624b0ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fe5d1dbe624b0ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fe5d1dbe624b0ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fe5d1dbe624b0ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fe5d1dbe624b0ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fe5d1dbe624b0ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fe5d1dbe624b0ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fe5d1dbe624b0ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fe5d1dbe624b0ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fe5d1dbe624b0ca)]
    fn rust_2fe5d1dbe624b0ca(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fe5d1dbe624b0ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fe5d1dbe624b0ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FE5D1DBE624B0CA,
        GROUP_NAME,
        "count_rust_playbook_1_200_rim_2fe5d1dbe624b0ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fe5d1dbe624b0ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fe5d1dbe624b0ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fe5d1dbe624b0ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fe5d1dbe624b0ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fe5d1dbe624b0ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fe5d1dbe624b0ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fe5d1dbe624b0ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fe5d1dbe624b0ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fe5d1dbe624b0ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fe5d1dbe624b0ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fe5d1dbe624b0ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fe5d1dbe624b0ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fe5d1dbe624b0ca)]
    fn reference_2fe5d1dbe624b0ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fe5d1dbe624b0ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6d41f93a60cc828(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6D41F93A60CC828,
        GROUP_NAME,
        "count_rust_symbian_3_1_200_e6d41f93a60cc828"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6d41f93a60cc828)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6d41f93a60cc828)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6d41f93a60cc828)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6d41f93a60cc828)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6d41f93a60cc828)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6d41f93a60cc828)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6d41f93a60cc828)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6d41f93a60cc828)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6d41f93a60cc828)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6d41f93a60cc828)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6d41f93a60cc828)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6d41f93a60cc828)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6d41f93a60cc828)]
    fn rust_e6d41f93a60cc828(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6d41f93a60cc828"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6d41f93a60cc828(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6D41F93A60CC828,
        GROUP_NAME,
        "count_rust_symbian_3_1_200_e6d41f93a60cc828"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6d41f93a60cc828)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6d41f93a60cc828)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6d41f93a60cc828)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6d41f93a60cc828)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6d41f93a60cc828)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6d41f93a60cc828)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6d41f93a60cc828)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6d41f93a60cc828)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6d41f93a60cc828)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6d41f93a60cc828)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6d41f93a60cc828)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6d41f93a60cc828)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6d41f93a60cc828)]
    fn reference_e6d41f93a60cc828(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6d41f93a60cc828"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6d42693a60cd40d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6D42693A60CD40D,
        GROUP_NAME,
        "count_rust_symbian_3_1_200_e6d42693a60cd40d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6d42693a60cd40d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6d42693a60cd40d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6d42693a60cd40d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6d42693a60cd40d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6d42693a60cd40d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6d42693a60cd40d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6d42693a60cd40d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6d42693a60cd40d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6d42693a60cd40d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6d42693a60cd40d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6d42693a60cd40d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6d42693a60cd40d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6d42693a60cd40d)]
    fn rust_e6d42693a60cd40d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6d42693a60cd40d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6d42693a60cd40d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6D42693A60CD40D,
        GROUP_NAME,
        "count_rust_symbian_3_1_200_e6d42693a60cd40d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6d42693a60cd40d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6d42693a60cd40d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6d42693a60cd40d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6d42693a60cd40d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6d42693a60cd40d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6d42693a60cd40d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6d42693a60cd40d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6d42693a60cd40d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6d42693a60cd40d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6d42693a60cd40d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6d42693a60cd40d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6d42693a60cd40d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6d42693a60cd40d)]
    fn reference_e6d42693a60cd40d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6d42693a60cd40d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1196db50e5921dda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1196DB50E5921DDA,
        GROUP_NAME,
        "count_rust_pattern_1196db50e5921dda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1196db50e5921dda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1196db50e5921dda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1196db50e5921dda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1196db50e5921dda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1196db50e5921dda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1196db50e5921dda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1196db50e5921dda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1196db50e5921dda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1196db50e5921dda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1196db50e5921dda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1196db50e5921dda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1196db50e5921dda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1196db50e5921dda)]
    fn rust_1196db50e5921dda(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1196db50e5921dda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1196db50e5921dda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1196DB50E5921DDA,
        GROUP_NAME,
        "count_rust_pattern_1196db50e5921dda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1196db50e5921dda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1196db50e5921dda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1196db50e5921dda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1196db50e5921dda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1196db50e5921dda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1196db50e5921dda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1196db50e5921dda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1196db50e5921dda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1196db50e5921dda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1196db50e5921dda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1196db50e5921dda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1196db50e5921dda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1196db50e5921dda)]
    fn reference_1196db50e5921dda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1196db50e5921dda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c7bca1c3402638c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C7BCA1C3402638C,
        GROUP_NAME,
        "count_pcre_nokia_en_d_0c7bca1c3402638c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c7bca1c3402638c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c7bca1c3402638c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c7bca1c3402638c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c7bca1c3402638c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c7bca1c3402638c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c7bca1c3402638c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c7bca1c3402638c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c7bca1c3402638c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c7bca1c3402638c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c7bca1c3402638c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c7bca1c3402638c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c7bca1c3402638c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c7bca1c3402638c)]
    fn native_0c7bca1c3402638c(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c7bca1c3402638c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c7bca1c3402638c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C7BCA1C3402638C,
        GROUP_NAME,
        "count_rust_nokia_en_d_0c7bca1c3402638c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c7bca1c3402638c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c7bca1c3402638c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c7bca1c3402638c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c7bca1c3402638c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c7bca1c3402638c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c7bca1c3402638c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c7bca1c3402638c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c7bca1c3402638c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c7bca1c3402638c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c7bca1c3402638c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c7bca1c3402638c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c7bca1c3402638c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c7bca1c3402638c)]
    fn rust_0c7bca1c3402638c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c7bca1c3402638c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c7bca1c3402638c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C7BCA1C3402638C,
        GROUP_NAME,
        "count_rust_nokia_en_d_0c7bca1c3402638c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c7bca1c3402638c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c7bca1c3402638c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c7bca1c3402638c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c7bca1c3402638c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c7bca1c3402638c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c7bca1c3402638c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c7bca1c3402638c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c7bca1c3402638c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c7bca1c3402638c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c7bca1c3402638c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c7bca1c3402638c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c7bca1c3402638c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c7bca1c3402638c)]
    fn reference_0c7bca1c3402638c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c7bca1c3402638c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a212b683dd48b54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A212B683DD48B54,
        GROUP_NAME,
        "count_pcre_java_d_d_d_8a212b683dd48b54"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a212b683dd48b54)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a212b683dd48b54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a212b683dd48b54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a212b683dd48b54)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a212b683dd48b54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a212b683dd48b54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a212b683dd48b54)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a212b683dd48b54)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a212b683dd48b54)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a212b683dd48b54)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a212b683dd48b54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a212b683dd48b54)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a212b683dd48b54)]
    fn native_8a212b683dd48b54(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a212b683dd48b54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a212b683dd48b54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A212B683DD48B54,
        GROUP_NAME,
        "count_rust_java_d_d_d_8a212b683dd48b54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a212b683dd48b54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a212b683dd48b54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a212b683dd48b54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a212b683dd48b54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a212b683dd48b54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a212b683dd48b54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a212b683dd48b54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a212b683dd48b54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a212b683dd48b54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a212b683dd48b54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a212b683dd48b54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a212b683dd48b54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a212b683dd48b54)]
    fn rust_8a212b683dd48b54(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a212b683dd48b54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a212b683dd48b54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A212B683DD48B54,
        GROUP_NAME,
        "count_rust_java_d_d_d_8a212b683dd48b54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a212b683dd48b54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a212b683dd48b54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a212b683dd48b54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a212b683dd48b54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a212b683dd48b54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a212b683dd48b54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a212b683dd48b54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a212b683dd48b54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a212b683dd48b54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a212b683dd48b54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a212b683dd48b54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a212b683dd48b54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a212b683dd48b54)]
    fn reference_8a212b683dd48b54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a212b683dd48b54"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d38f65e4df4172e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D38F65E4DF4172E9,
        GROUP_NAME,
        "count_pcre_firefox_0_200_tablet_d38f65e4df4172e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d38f65e4df4172e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d38f65e4df4172e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d38f65e4df4172e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d38f65e4df4172e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d38f65e4df4172e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d38f65e4df4172e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d38f65e4df4172e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d38f65e4df4172e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_d38f65e4df4172e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d38f65e4df4172e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_d38f65e4df4172e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d38f65e4df4172e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d38f65e4df4172e9)]
    fn native_d38f65e4df4172e9(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d38f65e4df4172e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d38f65e4df4172e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D38F65E4DF4172E9,
        GROUP_NAME,
        "count_rust_firefox_0_200_tablet_d38f65e4df4172e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d38f65e4df4172e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d38f65e4df4172e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d38f65e4df4172e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d38f65e4df4172e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d38f65e4df4172e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d38f65e4df4172e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d38f65e4df4172e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d38f65e4df4172e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d38f65e4df4172e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d38f65e4df4172e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d38f65e4df4172e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d38f65e4df4172e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d38f65e4df4172e9)]
    fn rust_d38f65e4df4172e9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d38f65e4df4172e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d38f65e4df4172e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D38F65E4DF4172E9,
        GROUP_NAME,
        "count_rust_firefox_0_200_tablet_d38f65e4df4172e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d38f65e4df4172e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d38f65e4df4172e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d38f65e4df4172e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d38f65e4df4172e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d38f65e4df4172e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d38f65e4df4172e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d38f65e4df4172e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d38f65e4df4172e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d38f65e4df4172e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d38f65e4df4172e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d38f65e4df4172e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d38f65e4df4172e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d38f65e4df4172e9)]
    fn reference_d38f65e4df4172e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d38f65e4df4172e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_51e9a3111721e45e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_51E9A3111721E45E,
        GROUP_NAME,
        "count_pcre_salesforce_d_d_51e9a3111721e45e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_51e9a3111721e45e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_51e9a3111721e45e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_51e9a3111721e45e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_51e9a3111721e45e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_51e9a3111721e45e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_51e9a3111721e45e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_51e9a3111721e45e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_51e9a3111721e45e)]
    #[bench::space_run(args = (8usize), setup = setup_native_51e9a3111721e45e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_51e9a3111721e45e)]
    #[bench::alternating(args = (10usize), setup = setup_native_51e9a3111721e45e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_51e9a3111721e45e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_51e9a3111721e45e)]
    fn native_51e9a3111721e45e(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_51e9a3111721e45e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51e9a3111721e45e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51E9A3111721E45E,
        GROUP_NAME,
        "count_rust_salesforce_d_d_51e9a3111721e45e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51e9a3111721e45e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51e9a3111721e45e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51e9a3111721e45e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51e9a3111721e45e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51e9a3111721e45e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51e9a3111721e45e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51e9a3111721e45e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51e9a3111721e45e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51e9a3111721e45e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51e9a3111721e45e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51e9a3111721e45e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51e9a3111721e45e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51e9a3111721e45e)]
    fn rust_51e9a3111721e45e(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51e9a3111721e45e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51e9a3111721e45e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51E9A3111721E45E,
        GROUP_NAME,
        "count_rust_salesforce_d_d_51e9a3111721e45e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51e9a3111721e45e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51e9a3111721e45e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51e9a3111721e45e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51e9a3111721e45e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51e9a3111721e45e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51e9a3111721e45e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51e9a3111721e45e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51e9a3111721e45e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51e9a3111721e45e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51e9a3111721e45e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51e9a3111721e45e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51e9a3111721e45e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51e9a3111721e45e)]
    fn reference_51e9a3111721e45e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51e9a3111721e45e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a03287a843070886(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A03287A843070886,
        GROUP_NAME,
        "count_pcre_fme_d_d_d_a03287a843070886"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a03287a843070886)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a03287a843070886)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a03287a843070886)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a03287a843070886)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a03287a843070886)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a03287a843070886)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a03287a843070886)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a03287a843070886)]
    #[bench::space_run(args = (8usize), setup = setup_native_a03287a843070886)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a03287a843070886)]
    #[bench::alternating(args = (10usize), setup = setup_native_a03287a843070886)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a03287a843070886)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a03287a843070886)]
    fn native_a03287a843070886(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a03287a843070886"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a03287a843070886(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A03287A843070886,
        GROUP_NAME,
        "count_rust_fme_d_d_d_a03287a843070886"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a03287a843070886)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a03287a843070886)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a03287a843070886)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a03287a843070886)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a03287a843070886)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a03287a843070886)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a03287a843070886)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a03287a843070886)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a03287a843070886)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a03287a843070886)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a03287a843070886)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a03287a843070886)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a03287a843070886)]
    fn rust_a03287a843070886(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a03287a843070886"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a03287a843070886(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A03287A843070886,
        GROUP_NAME,
        "count_rust_fme_d_d_d_a03287a843070886"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a03287a843070886)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a03287a843070886)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a03287a843070886)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a03287a843070886)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a03287a843070886)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a03287a843070886)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a03287a843070886)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a03287a843070886)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a03287a843070886)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a03287a843070886)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a03287a843070886)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a03287a843070886)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a03287a843070886)]
    fn reference_a03287a843070886(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a03287a843070886"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0144b735c425680c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0144B735C425680C,
        GROUP_NAME,
        "count_rust_reading_message_0_9_0144b735c425680c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0144b735c425680c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0144b735c425680c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0144b735c425680c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0144b735c425680c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0144b735c425680c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0144b735c425680c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0144b735c425680c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0144b735c425680c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0144b735c425680c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0144b735c425680c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0144b735c425680c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0144b735c425680c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0144b735c425680c)]
    fn rust_0144b735c425680c(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0144b735c425680c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0144b735c425680c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0144B735C425680C,
        GROUP_NAME,
        "count_rust_reading_message_0_9_0144b735c425680c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0144b735c425680c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0144b735c425680c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0144b735c425680c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0144b735c425680c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0144b735c425680c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0144b735c425680c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0144b735c425680c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0144b735c425680c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0144b735c425680c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0144b735c425680c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0144b735c425680c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0144b735c425680c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0144b735c425680c)]
    fn reference_0144b735c425680c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0144b735c425680c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4867d8499c61a09c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4867D8499C61A09C,
        GROUP_NAME,
        "count_pcre_avantgo_d_d_4867d8499c61a09c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4867d8499c61a09c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4867d8499c61a09c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4867d8499c61a09c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4867d8499c61a09c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4867d8499c61a09c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4867d8499c61a09c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4867d8499c61a09c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4867d8499c61a09c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4867d8499c61a09c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4867d8499c61a09c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4867d8499c61a09c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4867d8499c61a09c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4867d8499c61a09c)]
    fn native_4867d8499c61a09c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4867d8499c61a09c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4867d8499c61a09c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4867D8499C61A09C,
        GROUP_NAME,
        "count_rust_avantgo_d_d_4867d8499c61a09c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4867d8499c61a09c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4867d8499c61a09c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4867d8499c61a09c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4867d8499c61a09c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4867d8499c61a09c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4867d8499c61a09c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4867d8499c61a09c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4867d8499c61a09c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4867d8499c61a09c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4867d8499c61a09c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4867d8499c61a09c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4867d8499c61a09c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4867d8499c61a09c)]
    fn rust_4867d8499c61a09c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4867d8499c61a09c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4867d8499c61a09c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4867D8499C61A09C,
        GROUP_NAME,
        "count_rust_avantgo_d_d_4867d8499c61a09c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4867d8499c61a09c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4867d8499c61a09c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4867d8499c61a09c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4867d8499c61a09c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4867d8499c61a09c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4867d8499c61a09c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4867d8499c61a09c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4867d8499c61a09c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4867d8499c61a09c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4867d8499c61a09c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4867d8499c61a09c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4867d8499c61a09c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4867d8499c61a09c)]
    fn reference_4867d8499c61a09c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4867d8499c61a09c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79ccffd1850c9caf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79CCFFD1850C9CAF,
        GROUP_NAME,
        "count_pcre_onebrowser_d_d_79ccffd1850c9caf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79ccffd1850c9caf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79ccffd1850c9caf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79ccffd1850c9caf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79ccffd1850c9caf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79ccffd1850c9caf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79ccffd1850c9caf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79ccffd1850c9caf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79ccffd1850c9caf)]
    #[bench::space_run(args = (8usize), setup = setup_native_79ccffd1850c9caf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79ccffd1850c9caf)]
    #[bench::alternating(args = (10usize), setup = setup_native_79ccffd1850c9caf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79ccffd1850c9caf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79ccffd1850c9caf)]
    fn native_79ccffd1850c9caf(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79ccffd1850c9caf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79ccffd1850c9caf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79CCFFD1850C9CAF,
        GROUP_NAME,
        "count_rust_onebrowser_d_d_79ccffd1850c9caf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79ccffd1850c9caf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79ccffd1850c9caf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79ccffd1850c9caf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79ccffd1850c9caf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79ccffd1850c9caf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79ccffd1850c9caf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79ccffd1850c9caf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79ccffd1850c9caf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79ccffd1850c9caf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79ccffd1850c9caf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79ccffd1850c9caf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79ccffd1850c9caf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79ccffd1850c9caf)]
    fn rust_79ccffd1850c9caf(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79ccffd1850c9caf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79ccffd1850c9caf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79CCFFD1850C9CAF,
        GROUP_NAME,
        "count_rust_onebrowser_d_d_79ccffd1850c9caf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79ccffd1850c9caf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79ccffd1850c9caf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79ccffd1850c9caf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79ccffd1850c9caf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79ccffd1850c9caf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79ccffd1850c9caf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79ccffd1850c9caf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79ccffd1850c9caf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79ccffd1850c9caf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79ccffd1850c9caf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79ccffd1850c9caf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79ccffd1850c9caf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79ccffd1850c9caf)]
    fn reference_79ccffd1850c9caf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79ccffd1850c9caf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3ea9a9981f2cd31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3EA9A9981F2CD31,
        GROUP_NAME,
        "count_pcre_webtv_d_d_b3ea9a9981f2cd31"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3ea9a9981f2cd31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3ea9a9981f2cd31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3ea9a9981f2cd31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3ea9a9981f2cd31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3ea9a9981f2cd31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3ea9a9981f2cd31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3ea9a9981f2cd31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3ea9a9981f2cd31)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3ea9a9981f2cd31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3ea9a9981f2cd31)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3ea9a9981f2cd31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3ea9a9981f2cd31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3ea9a9981f2cd31)]
    fn native_b3ea9a9981f2cd31(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3ea9a9981f2cd31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3ea9a9981f2cd31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3EA9A9981F2CD31,
        GROUP_NAME,
        "count_rust_webtv_d_d_b3ea9a9981f2cd31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3ea9a9981f2cd31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3ea9a9981f2cd31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3ea9a9981f2cd31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3ea9a9981f2cd31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3ea9a9981f2cd31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3ea9a9981f2cd31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3ea9a9981f2cd31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3ea9a9981f2cd31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3ea9a9981f2cd31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3ea9a9981f2cd31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3ea9a9981f2cd31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3ea9a9981f2cd31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3ea9a9981f2cd31)]
    fn rust_b3ea9a9981f2cd31(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3ea9a9981f2cd31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3ea9a9981f2cd31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3EA9A9981F2CD31,
        GROUP_NAME,
        "count_rust_webtv_d_d_b3ea9a9981f2cd31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3ea9a9981f2cd31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3ea9a9981f2cd31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3ea9a9981f2cd31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3ea9a9981f2cd31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3ea9a9981f2cd31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3ea9a9981f2cd31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3ea9a9981f2cd31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3ea9a9981f2cd31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3ea9a9981f2cd31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3ea9a9981f2cd31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3ea9a9981f2cd31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3ea9a9981f2cd31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3ea9a9981f2cd31)]
    fn reference_b3ea9a9981f2cd31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3ea9a9981f2cd31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c3191a75695505f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C3191A75695505F3,
        GROUP_NAME,
        "count_pcre_symphony_d_d_c3191a75695505f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c3191a75695505f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c3191a75695505f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c3191a75695505f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c3191a75695505f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c3191a75695505f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c3191a75695505f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c3191a75695505f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c3191a75695505f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_c3191a75695505f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c3191a75695505f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_c3191a75695505f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c3191a75695505f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c3191a75695505f3)]
    fn native_c3191a75695505f3(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c3191a75695505f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3191a75695505f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3191A75695505F3,
        GROUP_NAME,
        "count_rust_symphony_d_d_c3191a75695505f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3191a75695505f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3191a75695505f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3191a75695505f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3191a75695505f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3191a75695505f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3191a75695505f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3191a75695505f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3191a75695505f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3191a75695505f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3191a75695505f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3191a75695505f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3191a75695505f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3191a75695505f3)]
    fn rust_c3191a75695505f3(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3191a75695505f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3191a75695505f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3191A75695505F3,
        GROUP_NAME,
        "count_rust_symphony_d_d_c3191a75695505f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3191a75695505f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3191a75695505f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3191a75695505f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3191a75695505f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3191a75695505f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3191a75695505f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3191a75695505f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3191a75695505f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3191a75695505f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3191a75695505f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3191a75695505f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3191a75695505f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3191a75695505f3)]
    fn reference_c3191a75695505f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3191a75695505f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_348cd9968aca615f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_348CD9968ACA615F,
        GROUP_NAME,
        "count_pcre_opios_d_d_d_348cd9968aca615f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_348cd9968aca615f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_348cd9968aca615f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_348cd9968aca615f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_348cd9968aca615f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_348cd9968aca615f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_348cd9968aca615f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_348cd9968aca615f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_348cd9968aca615f)]
    #[bench::space_run(args = (8usize), setup = setup_native_348cd9968aca615f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_348cd9968aca615f)]
    #[bench::alternating(args = (10usize), setup = setup_native_348cd9968aca615f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_348cd9968aca615f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_348cd9968aca615f)]
    fn native_348cd9968aca615f(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_348cd9968aca615f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_348cd9968aca615f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_348CD9968ACA615F,
        GROUP_NAME,
        "count_rust_opios_d_d_d_348cd9968aca615f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_348cd9968aca615f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_348cd9968aca615f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_348cd9968aca615f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_348cd9968aca615f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_348cd9968aca615f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_348cd9968aca615f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_348cd9968aca615f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_348cd9968aca615f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_348cd9968aca615f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_348cd9968aca615f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_348cd9968aca615f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_348cd9968aca615f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_348cd9968aca615f)]
    fn rust_348cd9968aca615f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_348cd9968aca615f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_348cd9968aca615f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_348CD9968ACA615F,
        GROUP_NAME,
        "count_rust_opios_d_d_d_348cd9968aca615f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_348cd9968aca615f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_348cd9968aca615f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_348cd9968aca615f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_348cd9968aca615f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_348cd9968aca615f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_348cd9968aca615f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_348cd9968aca615f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_348cd9968aca615f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_348cd9968aca615f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_348cd9968aca615f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_348cd9968aca615f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_348cd9968aca615f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_348cd9968aca615f)]
    fn reference_348cd9968aca615f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_348cd9968aca615f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5783a02e78604f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5783A02E78604F0D,
        GROUP_NAME,
        "count_pcre_coast_d_d_d_5783a02e78604f0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5783a02e78604f0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5783a02e78604f0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5783a02e78604f0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5783a02e78604f0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5783a02e78604f0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5783a02e78604f0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5783a02e78604f0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5783a02e78604f0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_5783a02e78604f0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5783a02e78604f0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_5783a02e78604f0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5783a02e78604f0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5783a02e78604f0d)]
    fn native_5783a02e78604f0d(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5783a02e78604f0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5783a02e78604f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5783A02E78604F0D,
        GROUP_NAME,
        "count_rust_coast_d_d_d_5783a02e78604f0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5783a02e78604f0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5783a02e78604f0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5783a02e78604f0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5783a02e78604f0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5783a02e78604f0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5783a02e78604f0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5783a02e78604f0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5783a02e78604f0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5783a02e78604f0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5783a02e78604f0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5783a02e78604f0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5783a02e78604f0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5783a02e78604f0d)]
    fn rust_5783a02e78604f0d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5783a02e78604f0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5783a02e78604f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5783A02E78604F0D,
        GROUP_NAME,
        "count_rust_coast_d_d_d_5783a02e78604f0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5783a02e78604f0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5783a02e78604f0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5783a02e78604f0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5783a02e78604f0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5783a02e78604f0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5783a02e78604f0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5783a02e78604f0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5783a02e78604f0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5783a02e78604f0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5783a02e78604f0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5783a02e78604f0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5783a02e78604f0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5783a02e78604f0d)]
    fn reference_5783a02e78604f0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5783a02e78604f0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7c51150f00d0ac9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7C51150F00D0AC9,
        GROUP_NAME,
        "count_pcre_topbuzz_d_d_d_f7c51150f00d0ac9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7c51150f00d0ac9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7c51150f00d0ac9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7c51150f00d0ac9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7c51150f00d0ac9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7c51150f00d0ac9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7c51150f00d0ac9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7c51150f00d0ac9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7c51150f00d0ac9)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7c51150f00d0ac9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7c51150f00d0ac9)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7c51150f00d0ac9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7c51150f00d0ac9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7c51150f00d0ac9)]
    fn native_f7c51150f00d0ac9(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7c51150f00d0ac9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7c51150f00d0ac9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7C51150F00D0AC9,
        GROUP_NAME,
        "count_rust_topbuzz_d_d_d_f7c51150f00d0ac9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7c51150f00d0ac9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7c51150f00d0ac9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7c51150f00d0ac9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7c51150f00d0ac9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7c51150f00d0ac9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7c51150f00d0ac9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7c51150f00d0ac9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7c51150f00d0ac9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7c51150f00d0ac9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7c51150f00d0ac9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7c51150f00d0ac9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7c51150f00d0ac9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7c51150f00d0ac9)]
    fn rust_f7c51150f00d0ac9(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7c51150f00d0ac9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7c51150f00d0ac9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7C51150F00D0AC9,
        GROUP_NAME,
        "count_rust_topbuzz_d_d_d_f7c51150f00d0ac9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7c51150f00d0ac9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7c51150f00d0ac9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7c51150f00d0ac9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7c51150f00d0ac9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7c51150f00d0ac9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7c51150f00d0ac9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7c51150f00d0ac9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7c51150f00d0ac9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7c51150f00d0ac9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7c51150f00d0ac9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7c51150f00d0ac9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7c51150f00d0ac9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7c51150f00d0ac9)]
    fn reference_f7c51150f00d0ac9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7c51150f00d0ac9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cab004de1d3f424f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CAB004DE1D3F424F,
        GROUP_NAME,
        "count_pcre_navigator_d_d_ab_cab004de1d3f424f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cab004de1d3f424f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cab004de1d3f424f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cab004de1d3f424f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cab004de1d3f424f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cab004de1d3f424f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cab004de1d3f424f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cab004de1d3f424f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cab004de1d3f424f)]
    #[bench::space_run(args = (8usize), setup = setup_native_cab004de1d3f424f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cab004de1d3f424f)]
    #[bench::alternating(args = (10usize), setup = setup_native_cab004de1d3f424f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cab004de1d3f424f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cab004de1d3f424f)]
    fn native_cab004de1d3f424f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cab004de1d3f424f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cab004de1d3f424f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAB004DE1D3F424F,
        GROUP_NAME,
        "count_rust_navigator_d_d_ab_cab004de1d3f424f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cab004de1d3f424f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cab004de1d3f424f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cab004de1d3f424f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cab004de1d3f424f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cab004de1d3f424f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cab004de1d3f424f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cab004de1d3f424f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cab004de1d3f424f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cab004de1d3f424f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cab004de1d3f424f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cab004de1d3f424f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cab004de1d3f424f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cab004de1d3f424f)]
    fn rust_cab004de1d3f424f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cab004de1d3f424f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cab004de1d3f424f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAB004DE1D3F424F,
        GROUP_NAME,
        "count_rust_navigator_d_d_ab_cab004de1d3f424f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cab004de1d3f424f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cab004de1d3f424f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cab004de1d3f424f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cab004de1d3f424f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cab004de1d3f424f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cab004de1d3f424f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cab004de1d3f424f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cab004de1d3f424f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cab004de1d3f424f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cab004de1d3f424f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cab004de1d3f424f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cab004de1d3f424f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cab004de1d3f424f)]
    fn reference_cab004de1d3f424f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cab004de1d3f424f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_112c599b61a537a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_112C599B61A537A9,
        GROUP_NAME,
        "count_pcre_flock_d_d_b_112c599b61a537a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_112c599b61a537a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_112c599b61a537a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_112c599b61a537a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_112c599b61a537a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_112c599b61a537a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_112c599b61a537a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_112c599b61a537a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_112c599b61a537a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_112c599b61a537a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_112c599b61a537a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_112c599b61a537a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_112c599b61a537a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_112c599b61a537a9)]
    fn native_112c599b61a537a9(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_112c599b61a537a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_112c599b61a537a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_112C599B61A537A9,
        GROUP_NAME,
        "count_rust_flock_d_d_b_112c599b61a537a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_112c599b61a537a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_112c599b61a537a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_112c599b61a537a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_112c599b61a537a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_112c599b61a537a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_112c599b61a537a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_112c599b61a537a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_112c599b61a537a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_112c599b61a537a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_112c599b61a537a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_112c599b61a537a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_112c599b61a537a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_112c599b61a537a9)]
    fn rust_112c599b61a537a9(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_112c599b61a537a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_112c599b61a537a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_112C599B61A537A9,
        GROUP_NAME,
        "count_rust_flock_d_d_b_112c599b61a537a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_112c599b61a537a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_112c599b61a537a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_112c599b61a537a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_112c599b61a537a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_112c599b61a537a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_112c599b61a537a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_112c599b61a537a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_112c599b61a537a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_112c599b61a537a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_112c599b61a537a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_112c599b61a537a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_112c599b61a537a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_112c599b61a537a9)]
    fn reference_112c599b61a537a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_112c599b61a537a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_576003e41fe9f8b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_576003E41FE9F8B4,
        GROUP_NAME,
        "count_pcre_firefox_d_d_b_576003e41fe9f8b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_576003e41fe9f8b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_576003e41fe9f8b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_576003e41fe9f8b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_576003e41fe9f8b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_576003e41fe9f8b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_576003e41fe9f8b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_576003e41fe9f8b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_576003e41fe9f8b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_576003e41fe9f8b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_576003e41fe9f8b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_576003e41fe9f8b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_576003e41fe9f8b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_576003e41fe9f8b4)]
    fn native_576003e41fe9f8b4(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_576003e41fe9f8b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_576003e41fe9f8b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_576003E41FE9F8B4,
        GROUP_NAME,
        "count_rust_firefox_d_d_b_576003e41fe9f8b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_576003e41fe9f8b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_576003e41fe9f8b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_576003e41fe9f8b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_576003e41fe9f8b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_576003e41fe9f8b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_576003e41fe9f8b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_576003e41fe9f8b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_576003e41fe9f8b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_576003e41fe9f8b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_576003e41fe9f8b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_576003e41fe9f8b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_576003e41fe9f8b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_576003e41fe9f8b4)]
    fn rust_576003e41fe9f8b4(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_576003e41fe9f8b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_576003e41fe9f8b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_576003E41FE9F8B4,
        GROUP_NAME,
        "count_rust_firefox_d_d_b_576003e41fe9f8b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_576003e41fe9f8b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_576003e41fe9f8b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_576003e41fe9f8b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_576003e41fe9f8b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_576003e41fe9f8b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_576003e41fe9f8b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_576003e41fe9f8b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_576003e41fe9f8b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_576003e41fe9f8b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_576003e41fe9f8b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_576003e41fe9f8b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_576003e41fe9f8b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_576003e41fe9f8b4)]
    fn reference_576003e41fe9f8b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_576003e41fe9f8b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1f067723151f499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1F067723151F499,
        GROUP_NAME,
        "count_pcre_firefox_d_d_a_e1f067723151f499"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1f067723151f499)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1f067723151f499)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1f067723151f499)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1f067723151f499)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1f067723151f499)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1f067723151f499)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1f067723151f499)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1f067723151f499)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1f067723151f499)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1f067723151f499)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1f067723151f499)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1f067723151f499)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1f067723151f499)]
    fn native_e1f067723151f499(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1f067723151f499"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1f067723151f499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1F067723151F499,
        GROUP_NAME,
        "count_rust_firefox_d_d_a_e1f067723151f499"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1f067723151f499)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1f067723151f499)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1f067723151f499)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1f067723151f499)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1f067723151f499)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1f067723151f499)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1f067723151f499)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1f067723151f499)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1f067723151f499)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1f067723151f499)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1f067723151f499)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1f067723151f499)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1f067723151f499)]
    fn rust_e1f067723151f499(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1f067723151f499"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1f067723151f499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1F067723151F499,
        GROUP_NAME,
        "count_rust_firefox_d_d_a_e1f067723151f499"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1f067723151f499)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1f067723151f499)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1f067723151f499)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1f067723151f499)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1f067723151f499)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1f067723151f499)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1f067723151f499)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1f067723151f499)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1f067723151f499)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1f067723151f499)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1f067723151f499)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1f067723151f499)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1f067723151f499)]
    fn reference_e1f067723151f499(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1f067723151f499"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9782d15b41e3d48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9782D15B41E3D48,
        GROUP_NAME,
        "count_pcre_fennec_d_d_pre_e9782d15b41e3d48"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9782d15b41e3d48)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9782d15b41e3d48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9782d15b41e3d48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9782d15b41e3d48)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9782d15b41e3d48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9782d15b41e3d48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9782d15b41e3d48)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9782d15b41e3d48)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9782d15b41e3d48)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9782d15b41e3d48)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9782d15b41e3d48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9782d15b41e3d48)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9782d15b41e3d48)]
    fn native_e9782d15b41e3d48(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9782d15b41e3d48"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9782d15b41e3d48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9782D15B41E3D48,
        GROUP_NAME,
        "count_rust_fennec_d_d_pre_e9782d15b41e3d48"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9782d15b41e3d48)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9782d15b41e3d48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9782d15b41e3d48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9782d15b41e3d48)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9782d15b41e3d48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9782d15b41e3d48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9782d15b41e3d48)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9782d15b41e3d48)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9782d15b41e3d48)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9782d15b41e3d48)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9782d15b41e3d48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9782d15b41e3d48)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9782d15b41e3d48)]
    fn rust_e9782d15b41e3d48(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9782d15b41e3d48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9782d15b41e3d48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9782D15B41E3D48,
        GROUP_NAME,
        "count_rust_fennec_d_d_pre_e9782d15b41e3d48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9782d15b41e3d48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9782d15b41e3d48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9782d15b41e3d48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9782d15b41e3d48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9782d15b41e3d48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9782d15b41e3d48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9782d15b41e3d48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9782d15b41e3d48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9782d15b41e3d48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9782d15b41e3d48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9782d15b41e3d48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9782d15b41e3d48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9782d15b41e3d48)]
    fn reference_e9782d15b41e3d48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9782d15b41e3d48"
        );
        std::hint::black_box(result)
    }
    fn setup_native_045e1ccab75aba85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_045E1CCAB75ABA85,
        GROUP_NAME,
        "count_pcre_samsungbrowser_d_d_045e1ccab75aba85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_045e1ccab75aba85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_045e1ccab75aba85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_045e1ccab75aba85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_045e1ccab75aba85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_045e1ccab75aba85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_045e1ccab75aba85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_045e1ccab75aba85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_045e1ccab75aba85)]
    #[bench::space_run(args = (8usize), setup = setup_native_045e1ccab75aba85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_045e1ccab75aba85)]
    #[bench::alternating(args = (10usize), setup = setup_native_045e1ccab75aba85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_045e1ccab75aba85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_045e1ccab75aba85)]
    fn native_045e1ccab75aba85(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_045e1ccab75aba85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_045e1ccab75aba85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_045E1CCAB75ABA85,
        GROUP_NAME,
        "count_rust_samsungbrowser_d_d_045e1ccab75aba85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_045e1ccab75aba85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_045e1ccab75aba85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_045e1ccab75aba85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_045e1ccab75aba85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_045e1ccab75aba85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_045e1ccab75aba85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_045e1ccab75aba85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_045e1ccab75aba85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_045e1ccab75aba85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_045e1ccab75aba85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_045e1ccab75aba85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_045e1ccab75aba85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_045e1ccab75aba85)]
    fn rust_045e1ccab75aba85(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_045e1ccab75aba85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_045e1ccab75aba85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_045E1CCAB75ABA85,
        GROUP_NAME,
        "count_rust_samsungbrowser_d_d_045e1ccab75aba85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_045e1ccab75aba85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_045e1ccab75aba85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_045e1ccab75aba85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_045e1ccab75aba85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_045e1ccab75aba85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_045e1ccab75aba85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_045e1ccab75aba85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_045e1ccab75aba85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_045e1ccab75aba85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_045e1ccab75aba85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_045e1ccab75aba85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_045e1ccab75aba85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_045e1ccab75aba85)]
    fn reference_045e1ccab75aba85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_045e1ccab75aba85"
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
                criterion::BenchmarkId::new(NATIVE_5DDC28A1F7C9D335.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ddc28a1f7c9d335(regime);
                    bencher.iter(|| native_5ddc28a1f7c9d335(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DDC28A1F7C9D335.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ddc28a1f7c9d335(regime);
                    bencher.iter(|| rust_5ddc28a1f7c9d335(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DDC28A1F7C9D335.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ddc28a1f7c9d335(regime);
                    bencher.iter(|| reference_5ddc28a1f7c9d335(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2A2FDD1F7F1CA17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2a2fdd1f7f1ca17(regime);
                    bencher.iter(|| native_a2a2fdd1f7f1ca17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2A2FDD1F7F1CA17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2a2fdd1f7f1ca17(regime);
                    bencher.iter(|| rust_a2a2fdd1f7f1ca17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2A2FDD1F7F1CA17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2a2fdd1f7f1ca17(regime);
                    bencher.iter(|| reference_a2a2fdd1f7f1ca17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3558AAD0783841F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3558aad0783841f(regime);
                    bencher.iter(|| native_b3558aad0783841f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3558AAD0783841F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3558aad0783841f(regime);
                    bencher.iter(|| rust_b3558aad0783841f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3558AAD0783841F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3558aad0783841f(regime);
                    bencher.iter(|| reference_b3558aad0783841f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE940FD8C6D2489E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae940fd8c6d2489e(regime);
                    bencher.iter(|| rust_ae940fd8c6d2489e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE940FD8C6D2489E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae940fd8c6d2489e(regime);
                    bencher.iter(|| reference_ae940fd8c6d2489e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_103E2513E948AF7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_103e2513e948af7f(regime);
                    bencher.iter(|| native_103e2513e948af7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_103E2513E948AF7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_103e2513e948af7f(regime);
                    bencher.iter(|| rust_103e2513e948af7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_103E2513E948AF7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_103e2513e948af7f(regime);
                    bencher.iter(|| reference_103e2513e948af7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BCB14E536462C18F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bcb14e536462c18f(regime);
                    bencher.iter(|| native_bcb14e536462c18f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCB14E536462C18F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcb14e536462c18f(regime);
                    bencher.iter(|| rust_bcb14e536462c18f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCB14E536462C18F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcb14e536462c18f(regime);
                    bencher.iter(|| reference_bcb14e536462c18f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D81CE35B1FE5023.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d81ce35b1fe5023(regime);
                    bencher.iter(|| native_7d81ce35b1fe5023(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D81CE35B1FE5023.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d81ce35b1fe5023(regime);
                    bencher.iter(|| rust_7d81ce35b1fe5023(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D81CE35B1FE5023.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d81ce35b1fe5023(regime);
                    bencher.iter(|| reference_7d81ce35b1fe5023(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CB1367A37664BBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2cb1367a37664bbb(regime);
                    bencher.iter(|| native_2cb1367a37664bbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CB1367A37664BBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cb1367a37664bbb(regime);
                    bencher.iter(|| rust_2cb1367a37664bbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CB1367A37664BBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cb1367a37664bbb(regime);
                    bencher.iter(|| reference_2cb1367a37664bbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B874E2884C06F017.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b874e2884c06f017(regime);
                    bencher.iter(|| rust_b874e2884c06f017(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B874E2884C06F017.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b874e2884c06f017(regime);
                    bencher.iter(|| reference_b874e2884c06f017(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2FE5D1DBE624B0CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2fe5d1dbe624b0ca(regime);
                    bencher.iter(|| native_2fe5d1dbe624b0ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FE5D1DBE624B0CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fe5d1dbe624b0ca(regime);
                    bencher.iter(|| rust_2fe5d1dbe624b0ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FE5D1DBE624B0CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fe5d1dbe624b0ca(regime);
                    bencher.iter(|| reference_2fe5d1dbe624b0ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6D41F93A60CC828.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6d41f93a60cc828(regime);
                    bencher.iter(|| rust_e6d41f93a60cc828(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6D41F93A60CC828.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6d41f93a60cc828(regime);
                    bencher.iter(|| reference_e6d41f93a60cc828(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6D42693A60CD40D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6d42693a60cd40d(regime);
                    bencher.iter(|| rust_e6d42693a60cd40d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6D42693A60CD40D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6d42693a60cd40d(regime);
                    bencher.iter(|| reference_e6d42693a60cd40d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1196DB50E5921DDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1196db50e5921dda(regime);
                    bencher.iter(|| rust_1196db50e5921dda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1196DB50E5921DDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1196db50e5921dda(regime);
                    bencher.iter(|| reference_1196db50e5921dda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C7BCA1C3402638C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c7bca1c3402638c(regime);
                    bencher.iter(|| native_0c7bca1c3402638c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C7BCA1C3402638C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c7bca1c3402638c(regime);
                    bencher.iter(|| rust_0c7bca1c3402638c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C7BCA1C3402638C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c7bca1c3402638c(regime);
                    bencher.iter(|| reference_0c7bca1c3402638c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A212B683DD48B54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a212b683dd48b54(regime);
                    bencher.iter(|| native_8a212b683dd48b54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A212B683DD48B54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a212b683dd48b54(regime);
                    bencher.iter(|| rust_8a212b683dd48b54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A212B683DD48B54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a212b683dd48b54(regime);
                    bencher.iter(|| reference_8a212b683dd48b54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D38F65E4DF4172E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d38f65e4df4172e9(regime);
                    bencher.iter(|| native_d38f65e4df4172e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D38F65E4DF4172E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d38f65e4df4172e9(regime);
                    bencher.iter(|| rust_d38f65e4df4172e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D38F65E4DF4172E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d38f65e4df4172e9(regime);
                    bencher.iter(|| reference_d38f65e4df4172e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_51E9A3111721E45E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_51e9a3111721e45e(regime);
                    bencher.iter(|| native_51e9a3111721e45e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51E9A3111721E45E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51e9a3111721e45e(regime);
                    bencher.iter(|| rust_51e9a3111721e45e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51E9A3111721E45E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51e9a3111721e45e(regime);
                    bencher.iter(|| reference_51e9a3111721e45e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A03287A843070886.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a03287a843070886(regime);
                    bencher.iter(|| native_a03287a843070886(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A03287A843070886.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a03287a843070886(regime);
                    bencher.iter(|| rust_a03287a843070886(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A03287A843070886.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a03287a843070886(regime);
                    bencher.iter(|| reference_a03287a843070886(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0144B735C425680C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0144b735c425680c(regime);
                    bencher.iter(|| rust_0144b735c425680c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0144B735C425680C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0144b735c425680c(regime);
                    bencher.iter(|| reference_0144b735c425680c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4867D8499C61A09C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4867d8499c61a09c(regime);
                    bencher.iter(|| native_4867d8499c61a09c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4867D8499C61A09C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4867d8499c61a09c(regime);
                    bencher.iter(|| rust_4867d8499c61a09c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4867D8499C61A09C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4867d8499c61a09c(regime);
                    bencher.iter(|| reference_4867d8499c61a09c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79CCFFD1850C9CAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79ccffd1850c9caf(regime);
                    bencher.iter(|| native_79ccffd1850c9caf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79CCFFD1850C9CAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79ccffd1850c9caf(regime);
                    bencher.iter(|| rust_79ccffd1850c9caf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79CCFFD1850C9CAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79ccffd1850c9caf(regime);
                    bencher.iter(|| reference_79ccffd1850c9caf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3EA9A9981F2CD31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3ea9a9981f2cd31(regime);
                    bencher.iter(|| native_b3ea9a9981f2cd31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3EA9A9981F2CD31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3ea9a9981f2cd31(regime);
                    bencher.iter(|| rust_b3ea9a9981f2cd31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3EA9A9981F2CD31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3ea9a9981f2cd31(regime);
                    bencher.iter(|| reference_b3ea9a9981f2cd31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C3191A75695505F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c3191a75695505f3(regime);
                    bencher.iter(|| native_c3191a75695505f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3191A75695505F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3191a75695505f3(regime);
                    bencher.iter(|| rust_c3191a75695505f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3191A75695505F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3191a75695505f3(regime);
                    bencher.iter(|| reference_c3191a75695505f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_348CD9968ACA615F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_348cd9968aca615f(regime);
                    bencher.iter(|| native_348cd9968aca615f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_348CD9968ACA615F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_348cd9968aca615f(regime);
                    bencher.iter(|| rust_348cd9968aca615f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_348CD9968ACA615F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_348cd9968aca615f(regime);
                    bencher.iter(|| reference_348cd9968aca615f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5783A02E78604F0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5783a02e78604f0d(regime);
                    bencher.iter(|| native_5783a02e78604f0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5783A02E78604F0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5783a02e78604f0d(regime);
                    bencher.iter(|| rust_5783a02e78604f0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5783A02E78604F0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5783a02e78604f0d(regime);
                    bencher.iter(|| reference_5783a02e78604f0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7C51150F00D0AC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7c51150f00d0ac9(regime);
                    bencher.iter(|| native_f7c51150f00d0ac9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7C51150F00D0AC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7c51150f00d0ac9(regime);
                    bencher.iter(|| rust_f7c51150f00d0ac9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7C51150F00D0AC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7c51150f00d0ac9(regime);
                    bencher.iter(|| reference_f7c51150f00d0ac9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CAB004DE1D3F424F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cab004de1d3f424f(regime);
                    bencher.iter(|| native_cab004de1d3f424f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAB004DE1D3F424F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cab004de1d3f424f(regime);
                    bencher.iter(|| rust_cab004de1d3f424f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAB004DE1D3F424F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cab004de1d3f424f(regime);
                    bencher.iter(|| reference_cab004de1d3f424f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_112C599B61A537A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_112c599b61a537a9(regime);
                    bencher.iter(|| native_112c599b61a537a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_112C599B61A537A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_112c599b61a537a9(regime);
                    bencher.iter(|| rust_112c599b61a537a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_112C599B61A537A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_112c599b61a537a9(regime);
                    bencher.iter(|| reference_112c599b61a537a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_576003E41FE9F8B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_576003e41fe9f8b4(regime);
                    bencher.iter(|| native_576003e41fe9f8b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_576003E41FE9F8B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_576003e41fe9f8b4(regime);
                    bencher.iter(|| rust_576003e41fe9f8b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_576003E41FE9F8B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_576003e41fe9f8b4(regime);
                    bencher.iter(|| reference_576003e41fe9f8b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1F067723151F499.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1f067723151f499(regime);
                    bencher.iter(|| native_e1f067723151f499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1F067723151F499.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1f067723151f499(regime);
                    bencher.iter(|| rust_e1f067723151f499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1F067723151F499.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1f067723151f499(regime);
                    bencher.iter(|| reference_e1f067723151f499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9782D15B41E3D48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9782d15b41e3d48(regime);
                    bencher.iter(|| native_e9782d15b41e3d48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9782D15B41E3D48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9782d15b41e3d48(regime);
                    bencher.iter(|| rust_e9782d15b41e3d48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9782D15B41E3D48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9782d15b41e3d48(regime);
                    bencher.iter(|| reference_e9782d15b41e3d48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_045E1CCAB75ABA85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_045e1ccab75aba85(regime);
                    bencher.iter(|| native_045e1ccab75aba85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_045E1CCAB75ABA85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_045e1ccab75aba85(regime);
                    bencher.iter(|| rust_045e1ccab75aba85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_045E1CCAB75ABA85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_045e1ccab75aba85(regime);
                    bencher.iter(|| reference_045e1ccab75aba85(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_5DDC28A1F7C9D335 , RUST_5DDC28A1F7C9D335 , REFERENCE_5DDC28A1F7C9D335 , NATIVE_A2A2FDD1F7F1CA17 , RUST_A2A2FDD1F7F1CA17 , REFERENCE_A2A2FDD1F7F1CA17 , NATIVE_B3558AAD0783841F , RUST_B3558AAD0783841F , REFERENCE_B3558AAD0783841F , RUST_AE940FD8C6D2489E , REFERENCE_AE940FD8C6D2489E , NATIVE_103E2513E948AF7F , RUST_103E2513E948AF7F , REFERENCE_103E2513E948AF7F , NATIVE_BCB14E536462C18F , RUST_BCB14E536462C18F , REFERENCE_BCB14E536462C18F , NATIVE_7D81CE35B1FE5023 , RUST_7D81CE35B1FE5023 , REFERENCE_7D81CE35B1FE5023 , NATIVE_2CB1367A37664BBB , RUST_2CB1367A37664BBB , REFERENCE_2CB1367A37664BBB , RUST_B874E2884C06F017 , REFERENCE_B874E2884C06F017 , NATIVE_2FE5D1DBE624B0CA , RUST_2FE5D1DBE624B0CA , REFERENCE_2FE5D1DBE624B0CA , RUST_E6D41F93A60CC828 , REFERENCE_E6D41F93A60CC828 , RUST_E6D42693A60CD40D , REFERENCE_E6D42693A60CD40D , RUST_1196DB50E5921DDA , REFERENCE_1196DB50E5921DDA , NATIVE_0C7BCA1C3402638C , RUST_0C7BCA1C3402638C , REFERENCE_0C7BCA1C3402638C , NATIVE_8A212B683DD48B54 , RUST_8A212B683DD48B54 , REFERENCE_8A212B683DD48B54 , NATIVE_D38F65E4DF4172E9 , RUST_D38F65E4DF4172E9 , REFERENCE_D38F65E4DF4172E9 , NATIVE_51E9A3111721E45E , RUST_51E9A3111721E45E , REFERENCE_51E9A3111721E45E , NATIVE_A03287A843070886 , RUST_A03287A843070886 , REFERENCE_A03287A843070886 , RUST_0144B735C425680C , REFERENCE_0144B735C425680C , NATIVE_4867D8499C61A09C , RUST_4867D8499C61A09C , REFERENCE_4867D8499C61A09C , NATIVE_79CCFFD1850C9CAF , RUST_79CCFFD1850C9CAF , REFERENCE_79CCFFD1850C9CAF , NATIVE_B3EA9A9981F2CD31 , RUST_B3EA9A9981F2CD31 , REFERENCE_B3EA9A9981F2CD31 , NATIVE_C3191A75695505F3 , RUST_C3191A75695505F3 , REFERENCE_C3191A75695505F3 , NATIVE_348CD9968ACA615F , RUST_348CD9968ACA615F , REFERENCE_348CD9968ACA615F , NATIVE_5783A02E78604F0D , RUST_5783A02E78604F0D , REFERENCE_5783A02E78604F0D , NATIVE_F7C51150F00D0AC9 , RUST_F7C51150F00D0AC9 , REFERENCE_F7C51150F00D0AC9 , NATIVE_CAB004DE1D3F424F , RUST_CAB004DE1D3F424F , REFERENCE_CAB004DE1D3F424F , NATIVE_112C599B61A537A9 , RUST_112C599B61A537A9 , REFERENCE_112C599B61A537A9 , NATIVE_576003E41FE9F8B4 , RUST_576003E41FE9F8B4 , REFERENCE_576003E41FE9F8B4 , NATIVE_E1F067723151F499 , RUST_E1F067723151F499 , REFERENCE_E1F067723151F499 , NATIVE_E9782D15B41E3D48 , RUST_E9782D15B41E3D48 , REFERENCE_E9782D15B41E3D48 , NATIVE_045E1CCAB75ABA85 , RUST_045E1CCAB75ABA85 , REFERENCE_045E1CCAB75ABA85] , } , } ,);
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
