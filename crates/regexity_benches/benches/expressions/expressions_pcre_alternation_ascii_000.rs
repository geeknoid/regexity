//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_000";
regexity::regex!(Native0, "(-((A|C|D|S|AD|AS|P)-)?>)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(-((A|C|D|S|AD|AS|P)-)?>)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(Windows (?:NT 5\\.2|NT 5\\.1))", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(Windows (?:NT 5\\.2|NT 5\\.1))", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(Win(?:dows NT |32NT\\/)6\\.0)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(Win(?:dows NT |32NT\\/)6\\.0)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(Win(?:dows NT |32NT\\/)6\\.1)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(Win(?:dows NT |32NT\\/)6\\.1)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(Win(?:dows NT |32NT\\/)6\\.2)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(Win(?:dows NT |32NT\\/)6\\.2)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(Win(?:dows NT |32NT\\/)6\\.3)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(Win(?:dows NT |32NT\\/)6\\.3)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(Win(?:dows NT |32NT\\/)6\\.4)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(Win(?:dows NT |32NT\\/)6\\.4)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(##(?:Inf|-Inf|NaN))", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(##(?:Inf|-Inf|NaN))", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "((\\%5C0+)|(\\%00+))", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "((\\%5C0+)|(\\%00+))", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(wap[\\-\\ ]browser|maui|netfront|obigo|teleca|up\\.browser|midp|Opera Mini)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(wap[\\-\\ ]browser|maui|netfront|obigo|teleca|up\\.browser|midp|Opera Mini)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "([[:space:]]{2,}|[[[:space:]]&&[^ ]])",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "([[:space:]]{2,}|[[[:space:]]&&[^ ]])",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(==|(?:!|>|<)=?)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(==|(?:!|>|<)=?)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(select|SELECT)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(select|SELECT)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(send|receive)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(send|receive)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(Changelog|releases\\/)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(Changelog|releases\\/)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(datetime|timestamp)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(datetime|timestamp)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(sp\\.|var\\.)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(sp\\.|var\\.)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(WeiboliteiOS|WeiboIntliOS)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(WeiboliteiOS|WeiboIntliOS)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(\\r\\n\\r\\n|\\n\\n)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(\\r\\n\\r\\n|\\n\\n)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(std_npm_args|local_npm_install_args|std_npm_install_args)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(std_npm_args|local_npm_install_args|std_npm_install_args)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(_task=login|_task=logout|_action=oauth)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(_task=login|_task=logout|_action=oauth)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(sql|database|mysql)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(sql|database|mysql)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(iPod|iPhone|iPad)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(iPod|iPhone|iPad)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(ham|nonspam|spam)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(ham|nonspam|spam)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(array|length|connect_ep)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(array|length|connect_ep)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(\\*\\*|\\*|\\?|[\\*\\?\\.\\|\\(\\)\\[\\]\\{\\}\\+\\\\\\\\\\^\\$])",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(\\*\\*|\\*|\\?|[\\*\\?\\.\\|\\(\\)\\[\\]\\{\\}\\+\\\\\\\\\\^\\$])",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(iPod|iPod touch|iPhone|iPad)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(iPod|iPod touch|iPhone|iPad)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(\\\\|\\./|//|\\.\\.)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(\\\\|\\./|//|\\.\\.)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(SettingsBlockComponent|settings-block|SettingsSectionComponent|settings-section)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(SettingsBlockComponent|settings-block|SettingsSectionComponent|settings-section)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(&&|\\|\\||==|<>)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(&&|\\|\\||==|<>)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(Maxthon|MyIE2|Uzbl|Shiira)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(Maxthon|MyIE2|Uzbl|Shiira)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(atob|btoa|;base64|base64,)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(atob|btoa|;base64|base64,)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 616usize,
        id: "6458bd5dd88909a5",
        pattern: "(-((A|C|D|S|AD|AS|P)-)?>)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/INRIA/zelus/blob/5f6e4903103e136f52cdcefc13a9bdcff0f53abd/tools/zelus.tmLanguage.json",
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
        index: 2252usize,
        id: "810d826c6d2b31a0",
        pattern: "(Windows (?:NT 5\\.2|NT 5\\.1))",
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
        index: 2246usize,
        id: "24139eb8aa017fb3",
        pattern: "(Win(?:dows NT |32NT\\/)6\\.0)",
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
        index: 2247usize,
        id: "241742b8aa04cc36",
        pattern: "(Win(?:dows NT |32NT\\/)6\\.1)",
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
        index: 2248usize,
        id: "241aaab8aa07b2c5",
        pattern: "(Win(?:dows NT |32NT\\/)6\\.2)",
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
        index: 2249usize,
        id: "241e1eb8aa0aadb8",
        pattern: "(Win(?:dows NT |32NT\\/)6\\.3)",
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
        index: 2250usize,
        id: "242146b8aa0d2787",
        pattern: "(Win(?:dows NT |32NT\\/)6\\.4)",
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
        index: 506usize,
        id: "ce29c21e56522c16",
        pattern: "(##(?:Inf|-Inf|NaN))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/BetterThanTomorrow/calva/blob/4c99d3ef0415ed87eba8c657d9da1db153a461f8/clojure.tmLanguage.json",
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
        index: 590usize,
        id: "6da188efd95a9684",
        pattern: "((\\%5C0+)|(\\%00+))",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Tools.php",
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
        index: 3239usize,
        id: "1d2529b6dfc4a4c8",
        pattern: "(wap[\\-\\ ]browser|maui|netfront|obigo|teleca|up\\.browser|midp|Opera Mini)",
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
        index: 2387usize,
        id: "bcbeac9a69d9157a",
        pattern: "([[:space:]]{2,}|[[[:space:]]&&[^ ]])",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/core_ext/string/filters.rb",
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
        index: 821usize,
        id: "d91bac470ca989b7",
        pattern: "(==|(?:!|>|<)=?)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ziglang/sublime-zig-language/blob/c16d871ccccb3749f5a4b824f3fd44b143114565/Syntaxes/Zig.tmLanguage.json",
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
        index: 3183usize,
        id: "1b197a4b9fa0e120",
        pattern: "(select|SELECT)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/contrib/mysqld-watcher.pl",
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
        index: 3184usize,
        id: "1b585431883f9f0f",
        pattern: "(send|receive)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/IRTT.pm",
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
        index: 1885usize,
        id: "1cb51bdcb737de11",
        pattern: "(Changelog|releases\\/)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/dev_sync.pl",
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
        index: 3037usize,
        id: "344668fadaa81b09",
        pattern: "(datetime|timestamp)",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/REST2/Util.pm",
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
        index: 3185usize,
        id: "6905fe609b11fd6c",
        pattern: "(sp\\.|var\\.)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Species.pm",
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
        index: 2242usize,
        id: "dfb2530e5b4848d1",
        pattern: "(WeiboliteiOS|WeiboIntliOS)",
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
        index: 2815usize,
        id: "e3d1d5cb8f6c28c8",
        pattern: "(\\r\\n\\r\\n|\\n\\n)",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Mime/Crypto/SMime.php",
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
        index: 3192usize,
        id: "07baa46fffcc3831",
        pattern: "(std_npm_args|local_npm_install_args|std_npm_install_args)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 2984usize,
        id: "5ce337daf0863c0a",
        pattern: "(_task=login|_task=logout|_action=oauth)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_oauth.php",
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
        index: 3187usize,
        id: "7b10c6dc03447aeb",
        pattern: "(sql|database|mysql)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/testMinimumPhpVersion.php",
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
        index: 3089usize,
        id: "a7bbb7c2f2dec759",
        pattern: "(iPod|iPhone|iPad)",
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
        index: 3066usize,
        id: "c9a9328aebfcea69",
        pattern: "(ham|nonspam|spam)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/logs-to-corpus-report",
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
        index: 3004usize,
        id: "cc71a1468690830d",
        pattern: "(array|length|connect_ep)",
        engine: "W3C XML Schema regex",
        url: "https://github.com/seL4/refos/blob/7d449d9fb102b1fd3b11dd82c49d4b56f7403e89/impl/cidl.xsd",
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
        index: 2603usize,
        id: "56120675e043d66e",
        pattern: "(\\*\\*|\\*|\\?|[\\*\\?\\.\\|\\(\\)\\[\\]\\{\\}\\+\\\\\\\\\\^\\$])",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/chef_fs/file_pattern.rb",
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
        index: 3093usize,
        id: "1158e1381a5da7d8",
        pattern: "(iPod|iPod touch|iPhone|iPad)",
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
        index: 2707usize,
        id: "36e01e22cbe740fd",
        pattern: "(\\\\|\\./|//|\\.\\.)",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Framework/Filesystem/Filesystem.php",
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
        index: 2162usize,
        id: "3c6f6c0b4d882f08",
        pattern: "(SettingsBlockComponent|settings-block|SettingsSectionComponent|settings-section)",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/tooling/danger/settings_sections.rb",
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
        index: 530usize,
        id: "4dd89f268dbb0d6c",
        pattern: "(&&|\\|\\||==|<>)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/INRIA/zelus/blob/5f6e4903103e136f52cdcefc13a9bdcff0f53abd/tools/zelus.tmLanguage.json",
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
        index: 2025usize,
        id: "6c12c01a015f5d42",
        pattern: "(Maxthon|MyIE2|Uzbl|Shiira)",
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
        index: 3006usize,
        id: "b4662db4f94fa4b3",
        pattern: "(atob|btoa|;base64|base64,)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/packers/Javascript_exploit_and_obfuscation.yar",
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
    fn setup_native_6458bd5dd88909a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6458BD5DD88909A5,
        GROUP_NAME,
        "count_pcre_a_c_d_s_6458bd5dd88909a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6458bd5dd88909a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6458bd5dd88909a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6458bd5dd88909a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6458bd5dd88909a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6458bd5dd88909a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6458bd5dd88909a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6458bd5dd88909a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6458bd5dd88909a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_6458bd5dd88909a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6458bd5dd88909a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_6458bd5dd88909a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6458bd5dd88909a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6458bd5dd88909a5)]
    fn native_6458bd5dd88909a5(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6458bd5dd88909a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6458bd5dd88909a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6458BD5DD88909A5,
        GROUP_NAME,
        "count_rust_a_c_d_s_6458bd5dd88909a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6458bd5dd88909a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6458bd5dd88909a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6458bd5dd88909a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6458bd5dd88909a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6458bd5dd88909a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6458bd5dd88909a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6458bd5dd88909a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6458bd5dd88909a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6458bd5dd88909a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6458bd5dd88909a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6458bd5dd88909a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6458bd5dd88909a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6458bd5dd88909a5)]
    fn rust_6458bd5dd88909a5(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6458bd5dd88909a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6458bd5dd88909a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6458BD5DD88909A5,
        GROUP_NAME,
        "count_rust_a_c_d_s_6458bd5dd88909a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6458bd5dd88909a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6458bd5dd88909a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6458bd5dd88909a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6458bd5dd88909a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6458bd5dd88909a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6458bd5dd88909a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6458bd5dd88909a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6458bd5dd88909a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6458bd5dd88909a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6458bd5dd88909a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6458bd5dd88909a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6458bd5dd88909a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6458bd5dd88909a5)]
    fn reference_6458bd5dd88909a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6458bd5dd88909a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_810d826c6d2b31a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_810D826C6D2B31A0,
        GROUP_NAME,
        "count_pcre_windows_nt_5_2_810d826c6d2b31a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_810d826c6d2b31a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_810d826c6d2b31a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_810d826c6d2b31a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_810d826c6d2b31a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_810d826c6d2b31a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_810d826c6d2b31a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_810d826c6d2b31a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_810d826c6d2b31a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_810d826c6d2b31a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_810d826c6d2b31a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_810d826c6d2b31a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_810d826c6d2b31a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_810d826c6d2b31a0)]
    fn native_810d826c6d2b31a0(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_810d826c6d2b31a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_810d826c6d2b31a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_810D826C6D2B31A0,
        GROUP_NAME,
        "count_rust_windows_nt_5_2_810d826c6d2b31a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_810d826c6d2b31a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_810d826c6d2b31a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_810d826c6d2b31a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_810d826c6d2b31a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_810d826c6d2b31a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_810d826c6d2b31a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_810d826c6d2b31a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_810d826c6d2b31a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_810d826c6d2b31a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_810d826c6d2b31a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_810d826c6d2b31a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_810d826c6d2b31a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_810d826c6d2b31a0)]
    fn rust_810d826c6d2b31a0(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_810d826c6d2b31a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_810d826c6d2b31a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_810D826C6D2B31A0,
        GROUP_NAME,
        "count_rust_windows_nt_5_2_810d826c6d2b31a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_810d826c6d2b31a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_810d826c6d2b31a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_810d826c6d2b31a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_810d826c6d2b31a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_810d826c6d2b31a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_810d826c6d2b31a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_810d826c6d2b31a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_810d826c6d2b31a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_810d826c6d2b31a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_810d826c6d2b31a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_810d826c6d2b31a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_810d826c6d2b31a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_810d826c6d2b31a0)]
    fn reference_810d826c6d2b31a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_810d826c6d2b31a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24139eb8aa017fb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24139EB8AA017FB3,
        GROUP_NAME,
        "count_rust_win_dows_nt_32nt_24139eb8aa017fb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24139eb8aa017fb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24139eb8aa017fb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24139eb8aa017fb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24139eb8aa017fb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24139eb8aa017fb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24139eb8aa017fb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24139eb8aa017fb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24139eb8aa017fb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24139eb8aa017fb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24139eb8aa017fb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24139eb8aa017fb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24139eb8aa017fb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24139eb8aa017fb3)]
    fn rust_24139eb8aa017fb3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24139eb8aa017fb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24139eb8aa017fb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24139EB8AA017FB3,
        GROUP_NAME,
        "count_rust_win_dows_nt_32nt_24139eb8aa017fb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24139eb8aa017fb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24139eb8aa017fb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24139eb8aa017fb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24139eb8aa017fb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24139eb8aa017fb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24139eb8aa017fb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24139eb8aa017fb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24139eb8aa017fb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24139eb8aa017fb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24139eb8aa017fb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24139eb8aa017fb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24139eb8aa017fb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24139eb8aa017fb3)]
    fn reference_24139eb8aa017fb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24139eb8aa017fb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_241742b8aa04cc36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_241742B8AA04CC36,
        GROUP_NAME,
        "count_rust_win_dows_nt_32nt_241742b8aa04cc36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_241742b8aa04cc36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_241742b8aa04cc36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_241742b8aa04cc36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_241742b8aa04cc36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_241742b8aa04cc36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_241742b8aa04cc36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_241742b8aa04cc36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_241742b8aa04cc36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_241742b8aa04cc36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_241742b8aa04cc36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_241742b8aa04cc36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_241742b8aa04cc36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_241742b8aa04cc36)]
    fn rust_241742b8aa04cc36(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_241742b8aa04cc36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_241742b8aa04cc36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_241742B8AA04CC36,
        GROUP_NAME,
        "count_rust_win_dows_nt_32nt_241742b8aa04cc36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_241742b8aa04cc36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_241742b8aa04cc36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_241742b8aa04cc36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_241742b8aa04cc36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_241742b8aa04cc36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_241742b8aa04cc36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_241742b8aa04cc36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_241742b8aa04cc36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_241742b8aa04cc36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_241742b8aa04cc36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_241742b8aa04cc36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_241742b8aa04cc36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_241742b8aa04cc36)]
    fn reference_241742b8aa04cc36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_241742b8aa04cc36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_241aaab8aa07b2c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_241AAAB8AA07B2C5,
        GROUP_NAME,
        "count_rust_win_dows_nt_32nt_241aaab8aa07b2c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_241aaab8aa07b2c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_241aaab8aa07b2c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_241aaab8aa07b2c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_241aaab8aa07b2c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_241aaab8aa07b2c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_241aaab8aa07b2c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_241aaab8aa07b2c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_241aaab8aa07b2c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_241aaab8aa07b2c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_241aaab8aa07b2c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_241aaab8aa07b2c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_241aaab8aa07b2c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_241aaab8aa07b2c5)]
    fn rust_241aaab8aa07b2c5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_241aaab8aa07b2c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_241aaab8aa07b2c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_241AAAB8AA07B2C5,
        GROUP_NAME,
        "count_rust_win_dows_nt_32nt_241aaab8aa07b2c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_241aaab8aa07b2c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_241aaab8aa07b2c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_241aaab8aa07b2c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_241aaab8aa07b2c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_241aaab8aa07b2c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_241aaab8aa07b2c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_241aaab8aa07b2c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_241aaab8aa07b2c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_241aaab8aa07b2c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_241aaab8aa07b2c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_241aaab8aa07b2c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_241aaab8aa07b2c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_241aaab8aa07b2c5)]
    fn reference_241aaab8aa07b2c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_241aaab8aa07b2c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_241e1eb8aa0aadb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_241E1EB8AA0AADB8,
        GROUP_NAME,
        "count_rust_win_dows_nt_32nt_241e1eb8aa0aadb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_241e1eb8aa0aadb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_241e1eb8aa0aadb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_241e1eb8aa0aadb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_241e1eb8aa0aadb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_241e1eb8aa0aadb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_241e1eb8aa0aadb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_241e1eb8aa0aadb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_241e1eb8aa0aadb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_241e1eb8aa0aadb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_241e1eb8aa0aadb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_241e1eb8aa0aadb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_241e1eb8aa0aadb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_241e1eb8aa0aadb8)]
    fn rust_241e1eb8aa0aadb8(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_241e1eb8aa0aadb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_241e1eb8aa0aadb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_241E1EB8AA0AADB8,
        GROUP_NAME,
        "count_rust_win_dows_nt_32nt_241e1eb8aa0aadb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_241e1eb8aa0aadb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_241e1eb8aa0aadb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_241e1eb8aa0aadb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_241e1eb8aa0aadb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_241e1eb8aa0aadb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_241e1eb8aa0aadb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_241e1eb8aa0aadb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_241e1eb8aa0aadb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_241e1eb8aa0aadb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_241e1eb8aa0aadb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_241e1eb8aa0aadb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_241e1eb8aa0aadb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_241e1eb8aa0aadb8)]
    fn reference_241e1eb8aa0aadb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_241e1eb8aa0aadb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_242146b8aa0d2787(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_242146B8AA0D2787,
        GROUP_NAME,
        "count_rust_win_dows_nt_32nt_242146b8aa0d2787"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_242146b8aa0d2787)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_242146b8aa0d2787)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_242146b8aa0d2787)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_242146b8aa0d2787)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_242146b8aa0d2787)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_242146b8aa0d2787)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_242146b8aa0d2787)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_242146b8aa0d2787)]
    #[bench::space_run(args = (8usize), setup = setup_rust_242146b8aa0d2787)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_242146b8aa0d2787)]
    #[bench::alternating(args = (10usize), setup = setup_rust_242146b8aa0d2787)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_242146b8aa0d2787)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_242146b8aa0d2787)]
    fn rust_242146b8aa0d2787(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_242146b8aa0d2787"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_242146b8aa0d2787(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_242146B8AA0D2787,
        GROUP_NAME,
        "count_rust_win_dows_nt_32nt_242146b8aa0d2787"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_242146b8aa0d2787)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_242146b8aa0d2787)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_242146b8aa0d2787)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_242146b8aa0d2787)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_242146b8aa0d2787)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_242146b8aa0d2787)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_242146b8aa0d2787)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_242146b8aa0d2787)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_242146b8aa0d2787)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_242146b8aa0d2787)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_242146b8aa0d2787)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_242146b8aa0d2787)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_242146b8aa0d2787)]
    fn reference_242146b8aa0d2787(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_242146b8aa0d2787"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce29c21e56522c16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE29C21E56522C16,
        GROUP_NAME,
        "count_rust_inf_inf_nan_ce29c21e56522c16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce29c21e56522c16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce29c21e56522c16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce29c21e56522c16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce29c21e56522c16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce29c21e56522c16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce29c21e56522c16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce29c21e56522c16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce29c21e56522c16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce29c21e56522c16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce29c21e56522c16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce29c21e56522c16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce29c21e56522c16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce29c21e56522c16)]
    fn rust_ce29c21e56522c16(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce29c21e56522c16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce29c21e56522c16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE29C21E56522C16,
        GROUP_NAME,
        "count_rust_inf_inf_nan_ce29c21e56522c16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce29c21e56522c16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce29c21e56522c16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce29c21e56522c16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce29c21e56522c16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce29c21e56522c16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce29c21e56522c16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce29c21e56522c16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce29c21e56522c16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce29c21e56522c16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce29c21e56522c16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce29c21e56522c16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce29c21e56522c16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce29c21e56522c16)]
    fn reference_ce29c21e56522c16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce29c21e56522c16"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6da188efd95a9684(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6DA188EFD95A9684,
        GROUP_NAME,
        "count_pcre_5c0_00_6da188efd95a9684"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6da188efd95a9684)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6da188efd95a9684)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6da188efd95a9684)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6da188efd95a9684)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6da188efd95a9684)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6da188efd95a9684)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6da188efd95a9684)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6da188efd95a9684)]
    #[bench::space_run(args = (8usize), setup = setup_native_6da188efd95a9684)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6da188efd95a9684)]
    #[bench::alternating(args = (10usize), setup = setup_native_6da188efd95a9684)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6da188efd95a9684)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6da188efd95a9684)]
    fn native_6da188efd95a9684(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6da188efd95a9684"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6da188efd95a9684(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DA188EFD95A9684,
        GROUP_NAME,
        "count_rust_5c0_00_6da188efd95a9684"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6da188efd95a9684)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6da188efd95a9684)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6da188efd95a9684)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6da188efd95a9684)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6da188efd95a9684)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6da188efd95a9684)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6da188efd95a9684)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6da188efd95a9684)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6da188efd95a9684)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6da188efd95a9684)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6da188efd95a9684)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6da188efd95a9684)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6da188efd95a9684)]
    fn rust_6da188efd95a9684(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6da188efd95a9684"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6da188efd95a9684(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DA188EFD95A9684,
        GROUP_NAME,
        "count_rust_5c0_00_6da188efd95a9684"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6da188efd95a9684)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6da188efd95a9684)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6da188efd95a9684)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6da188efd95a9684)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6da188efd95a9684)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6da188efd95a9684)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6da188efd95a9684)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6da188efd95a9684)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6da188efd95a9684)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6da188efd95a9684)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6da188efd95a9684)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6da188efd95a9684)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6da188efd95a9684)]
    fn reference_6da188efd95a9684(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6da188efd95a9684"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d2529b6dfc4a4c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D2529B6DFC4A4C8,
        GROUP_NAME,
        "count_pcre_wap_browser_maui_netfront_1d2529b6dfc4a4c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d2529b6dfc4a4c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d2529b6dfc4a4c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d2529b6dfc4a4c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d2529b6dfc4a4c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d2529b6dfc4a4c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d2529b6dfc4a4c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d2529b6dfc4a4c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d2529b6dfc4a4c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d2529b6dfc4a4c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d2529b6dfc4a4c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d2529b6dfc4a4c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d2529b6dfc4a4c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d2529b6dfc4a4c8)]
    fn native_1d2529b6dfc4a4c8(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d2529b6dfc4a4c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d2529b6dfc4a4c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D2529B6DFC4A4C8,
        GROUP_NAME,
        "count_rust_wap_browser_maui_netfront_1d2529b6dfc4a4c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d2529b6dfc4a4c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d2529b6dfc4a4c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d2529b6dfc4a4c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d2529b6dfc4a4c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d2529b6dfc4a4c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d2529b6dfc4a4c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d2529b6dfc4a4c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d2529b6dfc4a4c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d2529b6dfc4a4c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d2529b6dfc4a4c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d2529b6dfc4a4c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d2529b6dfc4a4c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d2529b6dfc4a4c8)]
    fn rust_1d2529b6dfc4a4c8(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d2529b6dfc4a4c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d2529b6dfc4a4c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D2529B6DFC4A4C8,
        GROUP_NAME,
        "count_rust_wap_browser_maui_netfront_1d2529b6dfc4a4c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d2529b6dfc4a4c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d2529b6dfc4a4c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d2529b6dfc4a4c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d2529b6dfc4a4c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d2529b6dfc4a4c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d2529b6dfc4a4c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d2529b6dfc4a4c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d2529b6dfc4a4c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d2529b6dfc4a4c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d2529b6dfc4a4c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d2529b6dfc4a4c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d2529b6dfc4a4c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d2529b6dfc4a4c8)]
    fn reference_1d2529b6dfc4a4c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d2529b6dfc4a4c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bcbeac9a69d9157a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BCBEAC9A69D9157A,
        GROUP_NAME,
        "count_pcre_space_2_space_bcbeac9a69d9157a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bcbeac9a69d9157a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bcbeac9a69d9157a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bcbeac9a69d9157a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bcbeac9a69d9157a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bcbeac9a69d9157a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bcbeac9a69d9157a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bcbeac9a69d9157a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bcbeac9a69d9157a)]
    #[bench::space_run(args = (8usize), setup = setup_native_bcbeac9a69d9157a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bcbeac9a69d9157a)]
    #[bench::alternating(args = (10usize), setup = setup_native_bcbeac9a69d9157a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bcbeac9a69d9157a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bcbeac9a69d9157a)]
    fn native_bcbeac9a69d9157a(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bcbeac9a69d9157a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcbeac9a69d9157a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCBEAC9A69D9157A,
        GROUP_NAME,
        "count_rust_space_2_space_bcbeac9a69d9157a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcbeac9a69d9157a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcbeac9a69d9157a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcbeac9a69d9157a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcbeac9a69d9157a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcbeac9a69d9157a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcbeac9a69d9157a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcbeac9a69d9157a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcbeac9a69d9157a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcbeac9a69d9157a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcbeac9a69d9157a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcbeac9a69d9157a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcbeac9a69d9157a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcbeac9a69d9157a)]
    fn rust_bcbeac9a69d9157a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcbeac9a69d9157a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcbeac9a69d9157a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCBEAC9A69D9157A,
        GROUP_NAME,
        "count_rust_space_2_space_bcbeac9a69d9157a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcbeac9a69d9157a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcbeac9a69d9157a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcbeac9a69d9157a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcbeac9a69d9157a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcbeac9a69d9157a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcbeac9a69d9157a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcbeac9a69d9157a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcbeac9a69d9157a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcbeac9a69d9157a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcbeac9a69d9157a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcbeac9a69d9157a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcbeac9a69d9157a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcbeac9a69d9157a)]
    fn reference_bcbeac9a69d9157a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcbeac9a69d9157a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d91bac470ca989b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D91BAC470CA989B7,
        GROUP_NAME,
        "count_pcre_pattern_d91bac470ca989b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d91bac470ca989b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d91bac470ca989b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d91bac470ca989b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d91bac470ca989b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d91bac470ca989b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d91bac470ca989b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d91bac470ca989b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d91bac470ca989b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_d91bac470ca989b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d91bac470ca989b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_d91bac470ca989b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d91bac470ca989b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d91bac470ca989b7)]
    fn native_d91bac470ca989b7(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d91bac470ca989b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d91bac470ca989b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D91BAC470CA989B7,
        GROUP_NAME,
        "count_rust_pattern_d91bac470ca989b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d91bac470ca989b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d91bac470ca989b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d91bac470ca989b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d91bac470ca989b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d91bac470ca989b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d91bac470ca989b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d91bac470ca989b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d91bac470ca989b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d91bac470ca989b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d91bac470ca989b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d91bac470ca989b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d91bac470ca989b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d91bac470ca989b7)]
    fn rust_d91bac470ca989b7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d91bac470ca989b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d91bac470ca989b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D91BAC470CA989B7,
        GROUP_NAME,
        "count_rust_pattern_d91bac470ca989b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d91bac470ca989b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d91bac470ca989b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d91bac470ca989b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d91bac470ca989b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d91bac470ca989b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d91bac470ca989b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d91bac470ca989b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d91bac470ca989b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d91bac470ca989b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d91bac470ca989b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d91bac470ca989b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d91bac470ca989b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d91bac470ca989b7)]
    fn reference_d91bac470ca989b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d91bac470ca989b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b197a4b9fa0e120(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B197A4B9FA0E120,
        GROUP_NAME,
        "count_rust_select_select_1b197a4b9fa0e120"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b197a4b9fa0e120)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b197a4b9fa0e120)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b197a4b9fa0e120)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b197a4b9fa0e120)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b197a4b9fa0e120)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b197a4b9fa0e120)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b197a4b9fa0e120)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b197a4b9fa0e120)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b197a4b9fa0e120)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b197a4b9fa0e120)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b197a4b9fa0e120)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b197a4b9fa0e120)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b197a4b9fa0e120)]
    fn rust_1b197a4b9fa0e120(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b197a4b9fa0e120"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b197a4b9fa0e120(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B197A4B9FA0E120,
        GROUP_NAME,
        "count_rust_select_select_1b197a4b9fa0e120"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b197a4b9fa0e120)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b197a4b9fa0e120)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b197a4b9fa0e120)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b197a4b9fa0e120)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b197a4b9fa0e120)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b197a4b9fa0e120)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b197a4b9fa0e120)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b197a4b9fa0e120)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b197a4b9fa0e120)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b197a4b9fa0e120)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b197a4b9fa0e120)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b197a4b9fa0e120)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b197a4b9fa0e120)]
    fn reference_1b197a4b9fa0e120(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b197a4b9fa0e120"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b585431883f9f0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B585431883F9F0F,
        GROUP_NAME,
        "count_rust_send_receive_1b585431883f9f0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b585431883f9f0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b585431883f9f0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b585431883f9f0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b585431883f9f0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b585431883f9f0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b585431883f9f0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b585431883f9f0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b585431883f9f0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b585431883f9f0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b585431883f9f0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b585431883f9f0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b585431883f9f0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b585431883f9f0f)]
    fn rust_1b585431883f9f0f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b585431883f9f0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b585431883f9f0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B585431883F9F0F,
        GROUP_NAME,
        "count_rust_send_receive_1b585431883f9f0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b585431883f9f0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b585431883f9f0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b585431883f9f0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b585431883f9f0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b585431883f9f0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b585431883f9f0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b585431883f9f0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b585431883f9f0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b585431883f9f0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b585431883f9f0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b585431883f9f0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b585431883f9f0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b585431883f9f0f)]
    fn reference_1b585431883f9f0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b585431883f9f0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1cb51bdcb737de11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CB51BDCB737DE11,
        GROUP_NAME,
        "count_rust_changelog_releases_1cb51bdcb737de11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1cb51bdcb737de11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1cb51bdcb737de11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1cb51bdcb737de11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1cb51bdcb737de11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1cb51bdcb737de11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1cb51bdcb737de11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1cb51bdcb737de11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1cb51bdcb737de11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1cb51bdcb737de11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1cb51bdcb737de11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1cb51bdcb737de11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1cb51bdcb737de11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1cb51bdcb737de11)]
    fn rust_1cb51bdcb737de11(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1cb51bdcb737de11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cb51bdcb737de11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CB51BDCB737DE11,
        GROUP_NAME,
        "count_rust_changelog_releases_1cb51bdcb737de11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cb51bdcb737de11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cb51bdcb737de11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cb51bdcb737de11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cb51bdcb737de11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cb51bdcb737de11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cb51bdcb737de11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cb51bdcb737de11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cb51bdcb737de11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cb51bdcb737de11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cb51bdcb737de11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cb51bdcb737de11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cb51bdcb737de11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cb51bdcb737de11)]
    fn reference_1cb51bdcb737de11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cb51bdcb737de11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_344668fadaa81b09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_344668FADAA81B09,
        GROUP_NAME,
        "count_rust_datetime_timestamp_344668fadaa81b09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_344668fadaa81b09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_344668fadaa81b09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_344668fadaa81b09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_344668fadaa81b09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_344668fadaa81b09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_344668fadaa81b09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_344668fadaa81b09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_344668fadaa81b09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_344668fadaa81b09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_344668fadaa81b09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_344668fadaa81b09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_344668fadaa81b09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_344668fadaa81b09)]
    fn rust_344668fadaa81b09(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_344668fadaa81b09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_344668fadaa81b09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_344668FADAA81B09,
        GROUP_NAME,
        "count_rust_datetime_timestamp_344668fadaa81b09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_344668fadaa81b09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_344668fadaa81b09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_344668fadaa81b09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_344668fadaa81b09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_344668fadaa81b09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_344668fadaa81b09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_344668fadaa81b09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_344668fadaa81b09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_344668fadaa81b09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_344668fadaa81b09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_344668fadaa81b09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_344668fadaa81b09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_344668fadaa81b09)]
    fn reference_344668fadaa81b09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_344668fadaa81b09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6905fe609b11fd6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6905FE609B11FD6C,
        GROUP_NAME,
        "count_rust_sp_var_6905fe609b11fd6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6905fe609b11fd6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6905fe609b11fd6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6905fe609b11fd6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6905fe609b11fd6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6905fe609b11fd6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6905fe609b11fd6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6905fe609b11fd6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6905fe609b11fd6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6905fe609b11fd6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6905fe609b11fd6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6905fe609b11fd6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6905fe609b11fd6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6905fe609b11fd6c)]
    fn rust_6905fe609b11fd6c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6905fe609b11fd6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6905fe609b11fd6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6905FE609B11FD6C,
        GROUP_NAME,
        "count_rust_sp_var_6905fe609b11fd6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6905fe609b11fd6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6905fe609b11fd6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6905fe609b11fd6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6905fe609b11fd6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6905fe609b11fd6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6905fe609b11fd6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6905fe609b11fd6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6905fe609b11fd6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6905fe609b11fd6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6905fe609b11fd6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6905fe609b11fd6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6905fe609b11fd6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6905fe609b11fd6c)]
    fn reference_6905fe609b11fd6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6905fe609b11fd6c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dfb2530e5b4848d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFB2530E5B4848D1,
        GROUP_NAME,
        "count_pcre_weiboliteios_weibointlios_dfb2530e5b4848d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dfb2530e5b4848d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dfb2530e5b4848d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dfb2530e5b4848d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dfb2530e5b4848d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dfb2530e5b4848d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dfb2530e5b4848d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dfb2530e5b4848d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dfb2530e5b4848d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_dfb2530e5b4848d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dfb2530e5b4848d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_dfb2530e5b4848d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dfb2530e5b4848d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dfb2530e5b4848d1)]
    fn native_dfb2530e5b4848d1(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dfb2530e5b4848d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfb2530e5b4848d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFB2530E5B4848D1,
        GROUP_NAME,
        "count_rust_weiboliteios_weibointlios_dfb2530e5b4848d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfb2530e5b4848d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfb2530e5b4848d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfb2530e5b4848d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfb2530e5b4848d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfb2530e5b4848d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfb2530e5b4848d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfb2530e5b4848d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfb2530e5b4848d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfb2530e5b4848d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfb2530e5b4848d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfb2530e5b4848d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfb2530e5b4848d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfb2530e5b4848d1)]
    fn rust_dfb2530e5b4848d1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfb2530e5b4848d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfb2530e5b4848d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFB2530E5B4848D1,
        GROUP_NAME,
        "count_rust_weiboliteios_weibointlios_dfb2530e5b4848d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfb2530e5b4848d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfb2530e5b4848d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfb2530e5b4848d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfb2530e5b4848d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfb2530e5b4848d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfb2530e5b4848d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfb2530e5b4848d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfb2530e5b4848d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfb2530e5b4848d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfb2530e5b4848d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfb2530e5b4848d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfb2530e5b4848d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfb2530e5b4848d1)]
    fn reference_dfb2530e5b4848d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfb2530e5b4848d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3d1d5cb8f6c28c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3D1D5CB8F6C28C8,
        GROUP_NAME,
        "count_rust_r_n_r_n_e3d1d5cb8f6c28c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3d1d5cb8f6c28c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3d1d5cb8f6c28c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3d1d5cb8f6c28c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3d1d5cb8f6c28c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3d1d5cb8f6c28c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3d1d5cb8f6c28c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3d1d5cb8f6c28c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3d1d5cb8f6c28c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3d1d5cb8f6c28c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3d1d5cb8f6c28c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3d1d5cb8f6c28c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3d1d5cb8f6c28c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3d1d5cb8f6c28c8)]
    fn rust_e3d1d5cb8f6c28c8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3d1d5cb8f6c28c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3d1d5cb8f6c28c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3D1D5CB8F6C28C8,
        GROUP_NAME,
        "count_rust_r_n_r_n_e3d1d5cb8f6c28c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3d1d5cb8f6c28c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3d1d5cb8f6c28c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3d1d5cb8f6c28c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3d1d5cb8f6c28c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3d1d5cb8f6c28c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3d1d5cb8f6c28c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3d1d5cb8f6c28c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3d1d5cb8f6c28c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3d1d5cb8f6c28c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3d1d5cb8f6c28c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3d1d5cb8f6c28c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3d1d5cb8f6c28c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3d1d5cb8f6c28c8)]
    fn reference_e3d1d5cb8f6c28c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3d1d5cb8f6c28c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07baa46fffcc3831(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07BAA46FFFCC3831,
        GROUP_NAME,
        "count_pcre_std_npm_args_local_07baa46fffcc3831"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07baa46fffcc3831)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07baa46fffcc3831)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07baa46fffcc3831)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07baa46fffcc3831)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07baa46fffcc3831)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07baa46fffcc3831)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07baa46fffcc3831)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07baa46fffcc3831)]
    #[bench::space_run(args = (8usize), setup = setup_native_07baa46fffcc3831)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07baa46fffcc3831)]
    #[bench::alternating(args = (10usize), setup = setup_native_07baa46fffcc3831)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07baa46fffcc3831)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07baa46fffcc3831)]
    fn native_07baa46fffcc3831(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07baa46fffcc3831"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07baa46fffcc3831(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07BAA46FFFCC3831,
        GROUP_NAME,
        "count_rust_std_npm_args_local_07baa46fffcc3831"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07baa46fffcc3831)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07baa46fffcc3831)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07baa46fffcc3831)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07baa46fffcc3831)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07baa46fffcc3831)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07baa46fffcc3831)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07baa46fffcc3831)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07baa46fffcc3831)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07baa46fffcc3831)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07baa46fffcc3831)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07baa46fffcc3831)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07baa46fffcc3831)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07baa46fffcc3831)]
    fn rust_07baa46fffcc3831(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07baa46fffcc3831"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07baa46fffcc3831(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07BAA46FFFCC3831,
        GROUP_NAME,
        "count_rust_std_npm_args_local_07baa46fffcc3831"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07baa46fffcc3831)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07baa46fffcc3831)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07baa46fffcc3831)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07baa46fffcc3831)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07baa46fffcc3831)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07baa46fffcc3831)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07baa46fffcc3831)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07baa46fffcc3831)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07baa46fffcc3831)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07baa46fffcc3831)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07baa46fffcc3831)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07baa46fffcc3831)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07baa46fffcc3831)]
    fn reference_07baa46fffcc3831(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07baa46fffcc3831"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ce337daf0863c0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5CE337DAF0863C0A,
        GROUP_NAME,
        "count_pcre_task_login_task_logout_5ce337daf0863c0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ce337daf0863c0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ce337daf0863c0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ce337daf0863c0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ce337daf0863c0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ce337daf0863c0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ce337daf0863c0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ce337daf0863c0a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ce337daf0863c0a)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ce337daf0863c0a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ce337daf0863c0a)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ce337daf0863c0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ce337daf0863c0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ce337daf0863c0a)]
    fn native_5ce337daf0863c0a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ce337daf0863c0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ce337daf0863c0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CE337DAF0863C0A,
        GROUP_NAME,
        "count_rust_task_login_task_logout_5ce337daf0863c0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ce337daf0863c0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ce337daf0863c0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ce337daf0863c0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ce337daf0863c0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ce337daf0863c0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ce337daf0863c0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ce337daf0863c0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ce337daf0863c0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ce337daf0863c0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ce337daf0863c0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ce337daf0863c0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ce337daf0863c0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ce337daf0863c0a)]
    fn rust_5ce337daf0863c0a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ce337daf0863c0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ce337daf0863c0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CE337DAF0863C0A,
        GROUP_NAME,
        "count_rust_task_login_task_logout_5ce337daf0863c0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ce337daf0863c0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ce337daf0863c0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ce337daf0863c0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ce337daf0863c0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ce337daf0863c0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ce337daf0863c0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ce337daf0863c0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ce337daf0863c0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ce337daf0863c0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ce337daf0863c0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ce337daf0863c0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ce337daf0863c0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ce337daf0863c0a)]
    fn reference_5ce337daf0863c0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ce337daf0863c0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b10c6dc03447aeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B10C6DC03447AEB,
        GROUP_NAME,
        "count_rust_sql_database_mysql_7b10c6dc03447aeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b10c6dc03447aeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b10c6dc03447aeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b10c6dc03447aeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b10c6dc03447aeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b10c6dc03447aeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b10c6dc03447aeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b10c6dc03447aeb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b10c6dc03447aeb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b10c6dc03447aeb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b10c6dc03447aeb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b10c6dc03447aeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b10c6dc03447aeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b10c6dc03447aeb)]
    fn rust_7b10c6dc03447aeb(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b10c6dc03447aeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b10c6dc03447aeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B10C6DC03447AEB,
        GROUP_NAME,
        "count_rust_sql_database_mysql_7b10c6dc03447aeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b10c6dc03447aeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b10c6dc03447aeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b10c6dc03447aeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b10c6dc03447aeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b10c6dc03447aeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b10c6dc03447aeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b10c6dc03447aeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b10c6dc03447aeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b10c6dc03447aeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b10c6dc03447aeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b10c6dc03447aeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b10c6dc03447aeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b10c6dc03447aeb)]
    fn reference_7b10c6dc03447aeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b10c6dc03447aeb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7bbb7c2f2dec759(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7BBB7C2F2DEC759,
        GROUP_NAME,
        "count_pcre_ipod_iphone_ipad_a7bbb7c2f2dec759"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7bbb7c2f2dec759)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7bbb7c2f2dec759)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7bbb7c2f2dec759)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7bbb7c2f2dec759)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7bbb7c2f2dec759)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7bbb7c2f2dec759)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7bbb7c2f2dec759)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7bbb7c2f2dec759)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7bbb7c2f2dec759)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7bbb7c2f2dec759)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7bbb7c2f2dec759)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7bbb7c2f2dec759)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7bbb7c2f2dec759)]
    fn native_a7bbb7c2f2dec759(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7bbb7c2f2dec759"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7bbb7c2f2dec759(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7BBB7C2F2DEC759,
        GROUP_NAME,
        "count_rust_ipod_iphone_ipad_a7bbb7c2f2dec759"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7bbb7c2f2dec759)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7bbb7c2f2dec759)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7bbb7c2f2dec759)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7bbb7c2f2dec759)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7bbb7c2f2dec759)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7bbb7c2f2dec759)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7bbb7c2f2dec759)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7bbb7c2f2dec759)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7bbb7c2f2dec759)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7bbb7c2f2dec759)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7bbb7c2f2dec759)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7bbb7c2f2dec759)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7bbb7c2f2dec759)]
    fn rust_a7bbb7c2f2dec759(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7bbb7c2f2dec759"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7bbb7c2f2dec759(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7BBB7C2F2DEC759,
        GROUP_NAME,
        "count_rust_ipod_iphone_ipad_a7bbb7c2f2dec759"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7bbb7c2f2dec759)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7bbb7c2f2dec759)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7bbb7c2f2dec759)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7bbb7c2f2dec759)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7bbb7c2f2dec759)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7bbb7c2f2dec759)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7bbb7c2f2dec759)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7bbb7c2f2dec759)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7bbb7c2f2dec759)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7bbb7c2f2dec759)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7bbb7c2f2dec759)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7bbb7c2f2dec759)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7bbb7c2f2dec759)]
    fn reference_a7bbb7c2f2dec759(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7bbb7c2f2dec759"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9a9328aebfcea69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9A9328AEBFCEA69,
        GROUP_NAME,
        "count_rust_ham_nonspam_spam_c9a9328aebfcea69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9a9328aebfcea69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9a9328aebfcea69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9a9328aebfcea69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9a9328aebfcea69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9a9328aebfcea69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9a9328aebfcea69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9a9328aebfcea69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9a9328aebfcea69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9a9328aebfcea69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9a9328aebfcea69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9a9328aebfcea69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9a9328aebfcea69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9a9328aebfcea69)]
    fn rust_c9a9328aebfcea69(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9a9328aebfcea69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9a9328aebfcea69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9A9328AEBFCEA69,
        GROUP_NAME,
        "count_rust_ham_nonspam_spam_c9a9328aebfcea69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9a9328aebfcea69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9a9328aebfcea69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9a9328aebfcea69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9a9328aebfcea69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9a9328aebfcea69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9a9328aebfcea69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9a9328aebfcea69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9a9328aebfcea69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9a9328aebfcea69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9a9328aebfcea69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9a9328aebfcea69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9a9328aebfcea69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9a9328aebfcea69)]
    fn reference_c9a9328aebfcea69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9a9328aebfcea69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc71a1468690830d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC71A1468690830D,
        GROUP_NAME,
        "count_rust_array_length_connect_ep_cc71a1468690830d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc71a1468690830d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc71a1468690830d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc71a1468690830d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc71a1468690830d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc71a1468690830d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc71a1468690830d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc71a1468690830d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc71a1468690830d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc71a1468690830d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc71a1468690830d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc71a1468690830d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc71a1468690830d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc71a1468690830d)]
    fn rust_cc71a1468690830d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc71a1468690830d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc71a1468690830d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC71A1468690830D,
        GROUP_NAME,
        "count_rust_array_length_connect_ep_cc71a1468690830d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc71a1468690830d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc71a1468690830d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc71a1468690830d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc71a1468690830d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc71a1468690830d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc71a1468690830d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc71a1468690830d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc71a1468690830d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc71a1468690830d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc71a1468690830d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc71a1468690830d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc71a1468690830d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc71a1468690830d)]
    fn reference_cc71a1468690830d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc71a1468690830d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56120675e043d66e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56120675E043D66E,
        GROUP_NAME,
        "count_pcre_pattern_56120675e043d66e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56120675e043d66e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56120675e043d66e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56120675e043d66e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56120675e043d66e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56120675e043d66e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56120675e043d66e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56120675e043d66e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56120675e043d66e)]
    #[bench::space_run(args = (8usize), setup = setup_native_56120675e043d66e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56120675e043d66e)]
    #[bench::alternating(args = (10usize), setup = setup_native_56120675e043d66e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56120675e043d66e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56120675e043d66e)]
    fn native_56120675e043d66e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56120675e043d66e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56120675e043d66e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56120675E043D66E,
        GROUP_NAME,
        "count_rust_pattern_56120675e043d66e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56120675e043d66e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56120675e043d66e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56120675e043d66e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56120675e043d66e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56120675e043d66e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56120675e043d66e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56120675e043d66e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56120675e043d66e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56120675e043d66e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56120675e043d66e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56120675e043d66e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56120675e043d66e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56120675e043d66e)]
    fn rust_56120675e043d66e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56120675e043d66e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56120675e043d66e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56120675E043D66E,
        GROUP_NAME,
        "count_rust_pattern_56120675e043d66e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56120675e043d66e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56120675e043d66e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56120675e043d66e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56120675e043d66e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56120675e043d66e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56120675e043d66e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56120675e043d66e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56120675e043d66e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56120675e043d66e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56120675e043d66e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56120675e043d66e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56120675e043d66e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56120675e043d66e)]
    fn reference_56120675e043d66e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56120675e043d66e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1158e1381a5da7d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1158E1381A5DA7D8,
        GROUP_NAME,
        "count_pcre_ipod_ipod_touch_iphone_1158e1381a5da7d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1158e1381a5da7d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1158e1381a5da7d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1158e1381a5da7d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1158e1381a5da7d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1158e1381a5da7d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1158e1381a5da7d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1158e1381a5da7d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1158e1381a5da7d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_1158e1381a5da7d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1158e1381a5da7d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_1158e1381a5da7d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1158e1381a5da7d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1158e1381a5da7d8)]
    fn native_1158e1381a5da7d8(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1158e1381a5da7d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1158e1381a5da7d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1158E1381A5DA7D8,
        GROUP_NAME,
        "count_rust_ipod_ipod_touch_iphone_1158e1381a5da7d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1158e1381a5da7d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1158e1381a5da7d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1158e1381a5da7d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1158e1381a5da7d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1158e1381a5da7d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1158e1381a5da7d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1158e1381a5da7d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1158e1381a5da7d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1158e1381a5da7d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1158e1381a5da7d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1158e1381a5da7d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1158e1381a5da7d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1158e1381a5da7d8)]
    fn rust_1158e1381a5da7d8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1158e1381a5da7d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1158e1381a5da7d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1158E1381A5DA7D8,
        GROUP_NAME,
        "count_rust_ipod_ipod_touch_iphone_1158e1381a5da7d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1158e1381a5da7d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1158e1381a5da7d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1158e1381a5da7d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1158e1381a5da7d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1158e1381a5da7d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1158e1381a5da7d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1158e1381a5da7d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1158e1381a5da7d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1158e1381a5da7d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1158e1381a5da7d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1158e1381a5da7d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1158e1381a5da7d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1158e1381a5da7d8)]
    fn reference_1158e1381a5da7d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1158e1381a5da7d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36e01e22cbe740fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36E01E22CBE740FD,
        GROUP_NAME,
        "count_pcre_pattern_36e01e22cbe740fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36e01e22cbe740fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36e01e22cbe740fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36e01e22cbe740fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36e01e22cbe740fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36e01e22cbe740fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36e01e22cbe740fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36e01e22cbe740fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36e01e22cbe740fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_36e01e22cbe740fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36e01e22cbe740fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_36e01e22cbe740fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36e01e22cbe740fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36e01e22cbe740fd)]
    fn native_36e01e22cbe740fd(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36e01e22cbe740fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36e01e22cbe740fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36E01E22CBE740FD,
        GROUP_NAME,
        "count_rust_pattern_36e01e22cbe740fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36e01e22cbe740fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36e01e22cbe740fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36e01e22cbe740fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36e01e22cbe740fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36e01e22cbe740fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36e01e22cbe740fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36e01e22cbe740fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36e01e22cbe740fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36e01e22cbe740fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36e01e22cbe740fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36e01e22cbe740fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36e01e22cbe740fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36e01e22cbe740fd)]
    fn rust_36e01e22cbe740fd(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36e01e22cbe740fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36e01e22cbe740fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36E01E22CBE740FD,
        GROUP_NAME,
        "count_rust_pattern_36e01e22cbe740fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36e01e22cbe740fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36e01e22cbe740fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36e01e22cbe740fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36e01e22cbe740fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36e01e22cbe740fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36e01e22cbe740fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36e01e22cbe740fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36e01e22cbe740fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36e01e22cbe740fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36e01e22cbe740fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36e01e22cbe740fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36e01e22cbe740fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36e01e22cbe740fd)]
    fn reference_36e01e22cbe740fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36e01e22cbe740fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c6f6c0b4d882f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C6F6C0B4D882F08,
        GROUP_NAME,
        "count_pcre_settingsblockcomponent_setti_3c6f6c0b4d882f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c6f6c0b4d882f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c6f6c0b4d882f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c6f6c0b4d882f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c6f6c0b4d882f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c6f6c0b4d882f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c6f6c0b4d882f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c6f6c0b4d882f08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c6f6c0b4d882f08)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c6f6c0b4d882f08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c6f6c0b4d882f08)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c6f6c0b4d882f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c6f6c0b4d882f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c6f6c0b4d882f08)]
    fn native_3c6f6c0b4d882f08(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c6f6c0b4d882f08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c6f6c0b4d882f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C6F6C0B4D882F08,
        GROUP_NAME,
        "count_rust_settingsblockcomponent_setti_3c6f6c0b4d882f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c6f6c0b4d882f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c6f6c0b4d882f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c6f6c0b4d882f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c6f6c0b4d882f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c6f6c0b4d882f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c6f6c0b4d882f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c6f6c0b4d882f08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c6f6c0b4d882f08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c6f6c0b4d882f08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c6f6c0b4d882f08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c6f6c0b4d882f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c6f6c0b4d882f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c6f6c0b4d882f08)]
    fn rust_3c6f6c0b4d882f08(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c6f6c0b4d882f08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c6f6c0b4d882f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C6F6C0B4D882F08,
        GROUP_NAME,
        "count_rust_settingsblockcomponent_setti_3c6f6c0b4d882f08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c6f6c0b4d882f08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c6f6c0b4d882f08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c6f6c0b4d882f08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c6f6c0b4d882f08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c6f6c0b4d882f08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c6f6c0b4d882f08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c6f6c0b4d882f08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c6f6c0b4d882f08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c6f6c0b4d882f08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c6f6c0b4d882f08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c6f6c0b4d882f08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c6f6c0b4d882f08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c6f6c0b4d882f08)]
    fn reference_3c6f6c0b4d882f08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c6f6c0b4d882f08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4dd89f268dbb0d6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DD89F268DBB0D6C,
        GROUP_NAME,
        "count_rust_pattern_4dd89f268dbb0d6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4dd89f268dbb0d6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4dd89f268dbb0d6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4dd89f268dbb0d6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4dd89f268dbb0d6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4dd89f268dbb0d6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4dd89f268dbb0d6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4dd89f268dbb0d6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4dd89f268dbb0d6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4dd89f268dbb0d6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4dd89f268dbb0d6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4dd89f268dbb0d6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4dd89f268dbb0d6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4dd89f268dbb0d6c)]
    fn rust_4dd89f268dbb0d6c(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4dd89f268dbb0d6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4dd89f268dbb0d6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DD89F268DBB0D6C,
        GROUP_NAME,
        "count_rust_pattern_4dd89f268dbb0d6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4dd89f268dbb0d6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4dd89f268dbb0d6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4dd89f268dbb0d6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4dd89f268dbb0d6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4dd89f268dbb0d6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4dd89f268dbb0d6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4dd89f268dbb0d6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4dd89f268dbb0d6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4dd89f268dbb0d6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4dd89f268dbb0d6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4dd89f268dbb0d6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4dd89f268dbb0d6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4dd89f268dbb0d6c)]
    fn reference_4dd89f268dbb0d6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4dd89f268dbb0d6c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c12c01a015f5d42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C12C01A015F5D42,
        GROUP_NAME,
        "count_pcre_maxthon_myie2_uzbl_shiira_6c12c01a015f5d42"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c12c01a015f5d42)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c12c01a015f5d42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c12c01a015f5d42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c12c01a015f5d42)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c12c01a015f5d42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c12c01a015f5d42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c12c01a015f5d42)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c12c01a015f5d42)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c12c01a015f5d42)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c12c01a015f5d42)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c12c01a015f5d42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c12c01a015f5d42)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c12c01a015f5d42)]
    fn native_6c12c01a015f5d42(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c12c01a015f5d42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c12c01a015f5d42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C12C01A015F5D42,
        GROUP_NAME,
        "count_rust_maxthon_myie2_uzbl_shiira_6c12c01a015f5d42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c12c01a015f5d42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c12c01a015f5d42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c12c01a015f5d42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c12c01a015f5d42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c12c01a015f5d42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c12c01a015f5d42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c12c01a015f5d42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c12c01a015f5d42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c12c01a015f5d42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c12c01a015f5d42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c12c01a015f5d42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c12c01a015f5d42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c12c01a015f5d42)]
    fn rust_6c12c01a015f5d42(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c12c01a015f5d42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c12c01a015f5d42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C12C01A015F5D42,
        GROUP_NAME,
        "count_rust_maxthon_myie2_uzbl_shiira_6c12c01a015f5d42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c12c01a015f5d42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c12c01a015f5d42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c12c01a015f5d42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c12c01a015f5d42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c12c01a015f5d42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c12c01a015f5d42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c12c01a015f5d42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c12c01a015f5d42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c12c01a015f5d42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c12c01a015f5d42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c12c01a015f5d42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c12c01a015f5d42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c12c01a015f5d42)]
    fn reference_6c12c01a015f5d42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c12c01a015f5d42"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4662db4f94fa4b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B4662DB4F94FA4B3,
        GROUP_NAME,
        "count_pcre_atob_btoa_base64_base64_b4662db4f94fa4b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b4662db4f94fa4b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4662db4f94fa4b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4662db4f94fa4b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4662db4f94fa4b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4662db4f94fa4b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4662db4f94fa4b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4662db4f94fa4b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4662db4f94fa4b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4662db4f94fa4b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4662db4f94fa4b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4662db4f94fa4b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4662db4f94fa4b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4662db4f94fa4b3)]
    fn native_b4662db4f94fa4b3(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4662db4f94fa4b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4662db4f94fa4b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4662DB4F94FA4B3,
        GROUP_NAME,
        "count_rust_atob_btoa_base64_base64_b4662db4f94fa4b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4662db4f94fa4b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4662db4f94fa4b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4662db4f94fa4b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4662db4f94fa4b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4662db4f94fa4b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4662db4f94fa4b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4662db4f94fa4b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4662db4f94fa4b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4662db4f94fa4b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4662db4f94fa4b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4662db4f94fa4b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4662db4f94fa4b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4662db4f94fa4b3)]
    fn rust_b4662db4f94fa4b3(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4662db4f94fa4b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4662db4f94fa4b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4662DB4F94FA4B3,
        GROUP_NAME,
        "count_rust_atob_btoa_base64_base64_b4662db4f94fa4b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4662db4f94fa4b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4662db4f94fa4b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4662db4f94fa4b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4662db4f94fa4b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4662db4f94fa4b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4662db4f94fa4b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4662db4f94fa4b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4662db4f94fa4b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4662db4f94fa4b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4662db4f94fa4b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4662db4f94fa4b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4662db4f94fa4b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4662db4f94fa4b3)]
    fn reference_b4662db4f94fa4b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4662db4f94fa4b3"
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
                criterion::BenchmarkId::new(NATIVE_6458BD5DD88909A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6458bd5dd88909a5(regime);
                    bencher.iter(|| native_6458bd5dd88909a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6458BD5DD88909A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6458bd5dd88909a5(regime);
                    bencher.iter(|| rust_6458bd5dd88909a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6458BD5DD88909A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6458bd5dd88909a5(regime);
                    bencher.iter(|| reference_6458bd5dd88909a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_810D826C6D2B31A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_810d826c6d2b31a0(regime);
                    bencher.iter(|| native_810d826c6d2b31a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_810D826C6D2B31A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_810d826c6d2b31a0(regime);
                    bencher.iter(|| rust_810d826c6d2b31a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_810D826C6D2B31A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_810d826c6d2b31a0(regime);
                    bencher.iter(|| reference_810d826c6d2b31a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24139EB8AA017FB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24139eb8aa017fb3(regime);
                    bencher.iter(|| rust_24139eb8aa017fb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24139EB8AA017FB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24139eb8aa017fb3(regime);
                    bencher.iter(|| reference_24139eb8aa017fb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_241742B8AA04CC36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_241742b8aa04cc36(regime);
                    bencher.iter(|| rust_241742b8aa04cc36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_241742B8AA04CC36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_241742b8aa04cc36(regime);
                    bencher.iter(|| reference_241742b8aa04cc36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_241AAAB8AA07B2C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_241aaab8aa07b2c5(regime);
                    bencher.iter(|| rust_241aaab8aa07b2c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_241AAAB8AA07B2C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_241aaab8aa07b2c5(regime);
                    bencher.iter(|| reference_241aaab8aa07b2c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_241E1EB8AA0AADB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_241e1eb8aa0aadb8(regime);
                    bencher.iter(|| rust_241e1eb8aa0aadb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_241E1EB8AA0AADB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_241e1eb8aa0aadb8(regime);
                    bencher.iter(|| reference_241e1eb8aa0aadb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_242146B8AA0D2787.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_242146b8aa0d2787(regime);
                    bencher.iter(|| rust_242146b8aa0d2787(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_242146B8AA0D2787.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_242146b8aa0d2787(regime);
                    bencher.iter(|| reference_242146b8aa0d2787(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE29C21E56522C16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce29c21e56522c16(regime);
                    bencher.iter(|| rust_ce29c21e56522c16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE29C21E56522C16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce29c21e56522c16(regime);
                    bencher.iter(|| reference_ce29c21e56522c16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DA188EFD95A9684.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6da188efd95a9684(regime);
                    bencher.iter(|| native_6da188efd95a9684(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DA188EFD95A9684.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6da188efd95a9684(regime);
                    bencher.iter(|| rust_6da188efd95a9684(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DA188EFD95A9684.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6da188efd95a9684(regime);
                    bencher.iter(|| reference_6da188efd95a9684(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D2529B6DFC4A4C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d2529b6dfc4a4c8(regime);
                    bencher.iter(|| native_1d2529b6dfc4a4c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D2529B6DFC4A4C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d2529b6dfc4a4c8(regime);
                    bencher.iter(|| rust_1d2529b6dfc4a4c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D2529B6DFC4A4C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d2529b6dfc4a4c8(regime);
                    bencher.iter(|| reference_1d2529b6dfc4a4c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BCBEAC9A69D9157A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bcbeac9a69d9157a(regime);
                    bencher.iter(|| native_bcbeac9a69d9157a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCBEAC9A69D9157A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcbeac9a69d9157a(regime);
                    bencher.iter(|| rust_bcbeac9a69d9157a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCBEAC9A69D9157A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcbeac9a69d9157a(regime);
                    bencher.iter(|| reference_bcbeac9a69d9157a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D91BAC470CA989B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d91bac470ca989b7(regime);
                    bencher.iter(|| native_d91bac470ca989b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D91BAC470CA989B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d91bac470ca989b7(regime);
                    bencher.iter(|| rust_d91bac470ca989b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D91BAC470CA989B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d91bac470ca989b7(regime);
                    bencher.iter(|| reference_d91bac470ca989b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B197A4B9FA0E120.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b197a4b9fa0e120(regime);
                    bencher.iter(|| rust_1b197a4b9fa0e120(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B197A4B9FA0E120.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b197a4b9fa0e120(regime);
                    bencher.iter(|| reference_1b197a4b9fa0e120(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B585431883F9F0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b585431883f9f0f(regime);
                    bencher.iter(|| rust_1b585431883f9f0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B585431883F9F0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b585431883f9f0f(regime);
                    bencher.iter(|| reference_1b585431883f9f0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CB51BDCB737DE11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1cb51bdcb737de11(regime);
                    bencher.iter(|| rust_1cb51bdcb737de11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CB51BDCB737DE11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cb51bdcb737de11(regime);
                    bencher.iter(|| reference_1cb51bdcb737de11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_344668FADAA81B09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_344668fadaa81b09(regime);
                    bencher.iter(|| rust_344668fadaa81b09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_344668FADAA81B09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_344668fadaa81b09(regime);
                    bencher.iter(|| reference_344668fadaa81b09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6905FE609B11FD6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6905fe609b11fd6c(regime);
                    bencher.iter(|| rust_6905fe609b11fd6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6905FE609B11FD6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6905fe609b11fd6c(regime);
                    bencher.iter(|| reference_6905fe609b11fd6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFB2530E5B4848D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dfb2530e5b4848d1(regime);
                    bencher.iter(|| native_dfb2530e5b4848d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFB2530E5B4848D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfb2530e5b4848d1(regime);
                    bencher.iter(|| rust_dfb2530e5b4848d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFB2530E5B4848D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfb2530e5b4848d1(regime);
                    bencher.iter(|| reference_dfb2530e5b4848d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3D1D5CB8F6C28C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3d1d5cb8f6c28c8(regime);
                    bencher.iter(|| rust_e3d1d5cb8f6c28c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3D1D5CB8F6C28C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3d1d5cb8f6c28c8(regime);
                    bencher.iter(|| reference_e3d1d5cb8f6c28c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07BAA46FFFCC3831.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07baa46fffcc3831(regime);
                    bencher.iter(|| native_07baa46fffcc3831(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07BAA46FFFCC3831.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07baa46fffcc3831(regime);
                    bencher.iter(|| rust_07baa46fffcc3831(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07BAA46FFFCC3831.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07baa46fffcc3831(regime);
                    bencher.iter(|| reference_07baa46fffcc3831(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5CE337DAF0863C0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ce337daf0863c0a(regime);
                    bencher.iter(|| native_5ce337daf0863c0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CE337DAF0863C0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ce337daf0863c0a(regime);
                    bencher.iter(|| rust_5ce337daf0863c0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CE337DAF0863C0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ce337daf0863c0a(regime);
                    bencher.iter(|| reference_5ce337daf0863c0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B10C6DC03447AEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b10c6dc03447aeb(regime);
                    bencher.iter(|| rust_7b10c6dc03447aeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B10C6DC03447AEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b10c6dc03447aeb(regime);
                    bencher.iter(|| reference_7b10c6dc03447aeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7BBB7C2F2DEC759.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7bbb7c2f2dec759(regime);
                    bencher.iter(|| native_a7bbb7c2f2dec759(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7BBB7C2F2DEC759.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7bbb7c2f2dec759(regime);
                    bencher.iter(|| rust_a7bbb7c2f2dec759(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7BBB7C2F2DEC759.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7bbb7c2f2dec759(regime);
                    bencher.iter(|| reference_a7bbb7c2f2dec759(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9A9328AEBFCEA69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9a9328aebfcea69(regime);
                    bencher.iter(|| rust_c9a9328aebfcea69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9A9328AEBFCEA69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9a9328aebfcea69(regime);
                    bencher.iter(|| reference_c9a9328aebfcea69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC71A1468690830D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc71a1468690830d(regime);
                    bencher.iter(|| rust_cc71a1468690830d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC71A1468690830D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc71a1468690830d(regime);
                    bencher.iter(|| reference_cc71a1468690830d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56120675E043D66E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56120675e043d66e(regime);
                    bencher.iter(|| native_56120675e043d66e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56120675E043D66E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56120675e043d66e(regime);
                    bencher.iter(|| rust_56120675e043d66e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56120675E043D66E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56120675e043d66e(regime);
                    bencher.iter(|| reference_56120675e043d66e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1158E1381A5DA7D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1158e1381a5da7d8(regime);
                    bencher.iter(|| native_1158e1381a5da7d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1158E1381A5DA7D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1158e1381a5da7d8(regime);
                    bencher.iter(|| rust_1158e1381a5da7d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1158E1381A5DA7D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1158e1381a5da7d8(regime);
                    bencher.iter(|| reference_1158e1381a5da7d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36E01E22CBE740FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36e01e22cbe740fd(regime);
                    bencher.iter(|| native_36e01e22cbe740fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36E01E22CBE740FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36e01e22cbe740fd(regime);
                    bencher.iter(|| rust_36e01e22cbe740fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36E01E22CBE740FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36e01e22cbe740fd(regime);
                    bencher.iter(|| reference_36e01e22cbe740fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C6F6C0B4D882F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c6f6c0b4d882f08(regime);
                    bencher.iter(|| native_3c6f6c0b4d882f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C6F6C0B4D882F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c6f6c0b4d882f08(regime);
                    bencher.iter(|| rust_3c6f6c0b4d882f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C6F6C0B4D882F08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c6f6c0b4d882f08(regime);
                    bencher.iter(|| reference_3c6f6c0b4d882f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DD89F268DBB0D6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4dd89f268dbb0d6c(regime);
                    bencher.iter(|| rust_4dd89f268dbb0d6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DD89F268DBB0D6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4dd89f268dbb0d6c(regime);
                    bencher.iter(|| reference_4dd89f268dbb0d6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C12C01A015F5D42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c12c01a015f5d42(regime);
                    bencher.iter(|| native_6c12c01a015f5d42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C12C01A015F5D42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c12c01a015f5d42(regime);
                    bencher.iter(|| rust_6c12c01a015f5d42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C12C01A015F5D42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c12c01a015f5d42(regime);
                    bencher.iter(|| reference_6c12c01a015f5d42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4662DB4F94FA4B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4662db4f94fa4b3(regime);
                    bencher.iter(|| native_b4662db4f94fa4b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4662DB4F94FA4B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4662db4f94fa4b3(regime);
                    bencher.iter(|| rust_b4662db4f94fa4b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4662DB4F94FA4B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4662db4f94fa4b3(regime);
                    bencher.iter(|| reference_b4662db4f94fa4b3(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6458BD5DD88909A5 , RUST_6458BD5DD88909A5 , REFERENCE_6458BD5DD88909A5 , NATIVE_810D826C6D2B31A0 , RUST_810D826C6D2B31A0 , REFERENCE_810D826C6D2B31A0 , RUST_24139EB8AA017FB3 , REFERENCE_24139EB8AA017FB3 , RUST_241742B8AA04CC36 , REFERENCE_241742B8AA04CC36 , RUST_241AAAB8AA07B2C5 , REFERENCE_241AAAB8AA07B2C5 , RUST_241E1EB8AA0AADB8 , REFERENCE_241E1EB8AA0AADB8 , RUST_242146B8AA0D2787 , REFERENCE_242146B8AA0D2787 , RUST_CE29C21E56522C16 , REFERENCE_CE29C21E56522C16 , NATIVE_6DA188EFD95A9684 , RUST_6DA188EFD95A9684 , REFERENCE_6DA188EFD95A9684 , NATIVE_1D2529B6DFC4A4C8 , RUST_1D2529B6DFC4A4C8 , REFERENCE_1D2529B6DFC4A4C8 , NATIVE_BCBEAC9A69D9157A , RUST_BCBEAC9A69D9157A , REFERENCE_BCBEAC9A69D9157A , NATIVE_D91BAC470CA989B7 , RUST_D91BAC470CA989B7 , REFERENCE_D91BAC470CA989B7 , RUST_1B197A4B9FA0E120 , REFERENCE_1B197A4B9FA0E120 , RUST_1B585431883F9F0F , REFERENCE_1B585431883F9F0F , RUST_1CB51BDCB737DE11 , REFERENCE_1CB51BDCB737DE11 , RUST_344668FADAA81B09 , REFERENCE_344668FADAA81B09 , RUST_6905FE609B11FD6C , REFERENCE_6905FE609B11FD6C , NATIVE_DFB2530E5B4848D1 , RUST_DFB2530E5B4848D1 , REFERENCE_DFB2530E5B4848D1 , RUST_E3D1D5CB8F6C28C8 , REFERENCE_E3D1D5CB8F6C28C8 , NATIVE_07BAA46FFFCC3831 , RUST_07BAA46FFFCC3831 , REFERENCE_07BAA46FFFCC3831 , NATIVE_5CE337DAF0863C0A , RUST_5CE337DAF0863C0A , REFERENCE_5CE337DAF0863C0A , RUST_7B10C6DC03447AEB , REFERENCE_7B10C6DC03447AEB , NATIVE_A7BBB7C2F2DEC759 , RUST_A7BBB7C2F2DEC759 , REFERENCE_A7BBB7C2F2DEC759 , RUST_C9A9328AEBFCEA69 , REFERENCE_C9A9328AEBFCEA69 , RUST_CC71A1468690830D , REFERENCE_CC71A1468690830D , NATIVE_56120675E043D66E , RUST_56120675E043D66E , REFERENCE_56120675E043D66E , NATIVE_1158E1381A5DA7D8 , RUST_1158E1381A5DA7D8 , REFERENCE_1158E1381A5DA7D8 , NATIVE_36E01E22CBE740FD , RUST_36E01E22CBE740FD , REFERENCE_36E01E22CBE740FD , NATIVE_3C6F6C0B4D882F08 , RUST_3C6F6C0B4D882F08 , REFERENCE_3C6F6C0B4D882F08 , RUST_4DD89F268DBB0D6C , REFERENCE_4DD89F268DBB0D6C , NATIVE_6C12C01A015F5D42 , RUST_6C12C01A015F5D42 , REFERENCE_6C12C01A015F5D42 , NATIVE_B4662DB4F94FA4B3 , RUST_B4662DB4F94FA4B3 , REFERENCE_B4662DB4F94FA4B3] , } , } ,);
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
