//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_anchored_000";
regexity::regex!(Native0, "((?:^|[A-Z])[a-z]+)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "((?:^|[A-Z])[a-z]+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "((^|/)(bge-|e5-|uae-|gte-|text-)|embed|multilingual|minilm)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "((^|/)(bge-|e5-|uae-|gte-|text-)|embed|multilingual|minilm)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(^<!--|-->$)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(^<!--|-->$)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(^\\.|\\.\\.|\\.$)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(^\\.|\\.\\.|\\.$)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\.py$|\\.pyc$|\\.pyd$|Python)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\.py$|\\.pyc$|\\.pyd$|Python)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(Ubuntu|Kubuntu|Arch Linux|CentOS|Slackware|Gentoo|openSUSE|SUSE|Red Hat|Fedora|PCLinuxOS|Mageia|SerenityOS|(?:Free|Open|Net|\\b)BSD)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(Ubuntu|Kubuntu|Arch Linux|CentOS|Slackware|Gentoo|openSUSE|SUSE|Red Hat|Fedora|PCLinuxOS|Mageia|SerenityOS|(?:Free|Open|Net|\\b)BSD)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "([0-9a-f.-]+)\\.(nip|sslip)\\.io$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "([0-9a-f.-]+)\\.(nip|sslip)\\.io$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "((`(\\()?([a-z0-9_])+`(\\))?)|((\\()?([a-z0-9_])+(\\))?))$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "((`(\\()?([a-z0-9_])+`(\\))?)|((\\()?([a-z0-9_])+(\\))?))$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "((`(\\()?([a-z0-9_])+`(\\))?)|((\\()?([a-z0-9_])+(\\))?))\\.((`(\\()?([a-z0-9_])+`(\\))?)|((\\()?([a-z0-9_])+(\\))?))$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "((`(\\()?([a-z0-9_])+`(\\))?)|((\\()?([a-z0-9_])+(\\))?))\\.((`(\\()?([a-z0-9_])+`(\\))?)|((\\()?([a-z0-9_])+(\\))?))$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(^|\\r\\n)(From| |>)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(^|\\r\\n)(From| |>)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(^|&)(p|page_id|cat|tag)=?(&|$)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(^|&)(p|page_id|cat|tag)=?(&|$)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(^|\\\\)(int|float|bool|string|void|null|false|true|object|mixed)$",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(^|\\\\)(int|float|bool|string|void|null|false|true|object|mixed)$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(^|:)0+([0-9])", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(^|:)0+([0-9])", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(^|&)feed=rss(&|$)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(^|&)feed=rss(&|$)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(\\[|%5b)(]|%5d)$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(\\[|%5b)(]|%5d)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(composer|composer\\.phar)$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(composer|composer\\.phar)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(Dependency|Requirement)$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(Dependency|Requirement)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(\\r\\n|\\n|\\r)$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(\\r\\n|\\n|\\r)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(\\r\\n|\\n|\\r)\\z", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(\\r\\n|\\n|\\r)\\z", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(/share/(info|man))$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(/share/(info|man))$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(/(bin|include|libexec|lib|sbin|share|Frameworks))",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^(/(bin|include|libexec|lib|sbin|share|Frameworks))",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^([ALGP]+)[-v]([0-9.]+)(\\+|-or-later)?",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^([ALGP]+)[-v]([0-9.]+)(\\+|-or-later)?",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^([a-z]{2,3})(?:,|;|$)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^([a-z]{2,3})(?:,|;|$)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^([1-2][0-3]|[01]?[0-9])$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^([1-2][0-3]|[01]?[0-9])$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^([0-5][0-9]|[0-9])$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^([0-5][0-9]|[0-9])$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^([a-zA-Z_][a-zA-Z_0-9]*\\*?|\\*)$",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^([a-zA-Z_][a-zA-Z_0-9]*\\*?|\\*)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(?P<version>[0-9]\\.[0-9]|[0-9]{2,})",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(?P<version>[0-9]\\.[0-9]|[0-9]{2,})",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^((?:[0-9]{4}-[0-9]{1,2}-[0-9]{1,2})|last[ -]?(?:week|month|year)),((?:[0-9]{4}-[0-9]{1,2}-[0-9]{1,2})|today|now|yesterday|last[ -]?(?:week|month|year))$",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^((?:[0-9]{4}-[0-9]{1,2}-[0-9]{1,2})|last[ -]?(?:week|month|year)),((?:[0-9]{4}-[0-9]{1,2}-[0-9]{1,2})|today|now|yesterday|last[ -]?(?:week|month|year))$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^((xn--)?([A-Za-z0-9][A-Za-z0-9-]{0,61}[A-Za-z0-9])|([A-Za-z0-9]))$",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^((xn--)?([A-Za-z0-9][A-Za-z0-9-]{0,61}[A-Za-z0-9])|([A-Za-z0-9]))$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(1\\.[01]|2)$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(1\\.[01]|2)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(#[0-9a-fA-F]{6}|[a-zA-Z0-9-]*)$",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(#[0-9a-fA-F]{6}|[a-zA-Z0-9-]*)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(checks?|tests?)$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(checks?|tests?)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 565usize,
        id: "14fd5bc1c6c8235f",
        pattern: "((?:^|[A-Z])[a-z]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/tree/TreeToolbar.php",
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
        index: 602usize,
        id: "9608b14a8bdced52",
        pattern: "((^|/)(bge-|e5-|uae-|gte-|text-)|embed|multilingual|minilm)",
        engine: "Rust fancy-regex",
        url: "https://github.com/sigoden/aichat/blob/82976d349ad97ac9aae0655ad631dace5e2a6385/src/client/common.rs#L32",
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
        index: 2891usize,
        id: "df59ea885307e2f9",
        pattern: "(^<!--|-->$)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 2908usize,
        id: "ecec293cf7e7a83c",
        pattern: "(^\\.|\\.\\.|\\.$)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 2630usize,
        id: "119b4c7b1585706c",
        pattern: "(\\.py$|\\.pyc$|\\.pyd$|Python)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_PoetRATDoc.yar",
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
        index: 2220usize,
        id: "88d6ae8141453a1f",
        pattern: "(Ubuntu|Kubuntu|Arch Linux|CentOS|Slackware|Gentoo|openSUSE|SUSE|Red Hat|Fedora|PCLinuxOS|Mageia|SerenityOS|(?:Free|Open|Net|\\b)BSD)",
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
        index: 2339usize,
        id: "93607394e468073f",
        pattern: "([0-9a-f.-]+)\\.(nip|sslip)\\.io$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 603usize,
        id: "3f027e47f0826d0c",
        pattern: "((`(\\()?([a-z0-9_])+`(\\))?)|((\\()?([a-z0-9_])+(\\))?))$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/RequestSql.php",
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
        index: 604usize,
        id: "252becc1af907fdb",
        pattern: "((`(\\()?([a-z0-9_])+`(\\))?)|((\\()?([a-z0-9_])+(\\))?))\\.((`(\\()?([a-z0-9_])+`(\\))?)|((\\()?([a-z0-9_])+(\\))?))$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/RequestSql.php",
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
        index: 2971usize,
        id: "3c25291493aa10b9",
        pattern: "(^|\\r\\n)(From| |>)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_mime.php",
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
        index: 2930usize,
        id: "207c5904b9e9f981",
        pattern: "(^|&)(p|page_id|cat|tag)=?(&|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/canonical.php",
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
        index: 2965usize,
        id: "3954863f1aadb927",
        pattern: "(^|\\\\)(int|float|bool|string|void|null|false|true|object|mixed)$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/Analyzer/ClassLikeAnalyzer.php",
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
        index: 2939usize,
        id: "54b80f2c56ef4bc8",
        pattern: "(^|:)0+([0-9])",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/Requests/src/Ipv6.php",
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
        index: 2931usize,
        id: "120c0715c99c769a",
        pattern: "(^|&)feed=rss(&|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/canonical.php",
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
        index: 2692usize,
        id: "ff988e220f147249",
        pattern: "(\\[|%5b)(]|%5d)$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/UrlHelper.php",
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
        index: 3026usize,
        id: "e5a0842e2e5ee2d9",
        pattern: "(composer|composer\\.phar)$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Composer.php",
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
        index: 1914usize,
        id: "f7604ac691a734c8",
        pattern: "(Dependency|Requirement)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/requirement.rb",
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
        index: 2817usize,
        id: "2616c6a5fa42e3f2",
        pattern: "(\\r\\n|\\n|\\r)$",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/Internal/TokenPolyfill.php",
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
        index: 2818usize,
        id: "fb7c14083f91d860",
        pattern: "(\\r\\n|\\n|\\r)\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/ParserAbstract.php",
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
        index: 8968usize,
        id: "0caf8fa354b3334a",
        pattern: "^(/share/(info|man))$",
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
        index: 8962usize,
        id: "ce35a733ad4f389c",
        pattern: "^(/(bin|include|libexec|lib|sbin|share|Frameworks))",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 9711usize,
        id: "731e38d125c11154",
        pattern: "^([ALGP]+)[-v]([0-9.]+)(\\+|-or-later)?",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_plugin_api.php",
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
        index: 9873usize,
        id: "eaf720ae558b14fe",
        pattern: "^([a-z]{2,3})(?:,|;|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Common.php",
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
        index: 9693usize,
        id: "c11743ee758a6f2e",
        pattern: "^([1-2][0-3]|[01]?[0-9])$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/Datetime/DateTimePlus.php",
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
        index: 9648usize,
        id: "4fb2511b1ba1169a",
        pattern: "^([0-5][0-9]|[0-9])$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/Datetime/DateTimePlus.php",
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
        index: 9857usize,
        id: "3a0ffc7c7903c0f1",
        pattern: "^([a-zA-Z_][a-zA-Z_0-9]*\\*?|\\*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/Type/ParseTreeCreator.php",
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
        index: 9506usize,
        id: "ab241296254c8855",
        pattern: "^(?P<version>[0-9]\\.[0-9]|[0-9]{2,})",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Intl/Resources/bin/common.php",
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
        index: 8774usize,
        id: "2a33fffffc069bb2",
        pattern: "^((?:[0-9]{4}-[0-9]{1,2}-[0-9]{1,2})|last[ -]?(?:week|month|year)),((?:[0-9]{4}-[0-9]{1,2}-[0-9]{1,2})|today|now|yesterday|last[ -]?(?:week|month|year))$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Period/Range.php",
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
        index: 8819usize,
        id: "db1d3a66ac1ab794",
        pattern: "^((xn--)?([A-Za-z0-9][A-Za-z0-9-]{0,61}[A-Za-z0-9])|([A-Za-z0-9]))$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 8977usize,
        id: "2ada1eabd896a6fa",
        pattern: "^(1\\.[01]|2)$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Http/ServerRequest.php",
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
        index: 8742usize,
        id: "77435c2090602756",
        pattern: "^(#[0-9a-fA-F]{6}|[a-zA-Z0-9-]*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 10122usize,
        id: "ae5a20f0abdaf766",
        pattern: "^(checks?|tests?)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
    fn setup_native_14fd5bc1c6c8235f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_14FD5BC1C6C8235F,
        GROUP_NAME,
        "count_pcre_a_z_a_z_14fd5bc1c6c8235f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_14fd5bc1c6c8235f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_14fd5bc1c6c8235f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_14fd5bc1c6c8235f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_14fd5bc1c6c8235f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_14fd5bc1c6c8235f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_14fd5bc1c6c8235f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_14fd5bc1c6c8235f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_14fd5bc1c6c8235f)]
    #[bench::space_run(args = (8usize), setup = setup_native_14fd5bc1c6c8235f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_14fd5bc1c6c8235f)]
    #[bench::alternating(args = (10usize), setup = setup_native_14fd5bc1c6c8235f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_14fd5bc1c6c8235f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_14fd5bc1c6c8235f)]
    fn native_14fd5bc1c6c8235f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_14fd5bc1c6c8235f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14fd5bc1c6c8235f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14FD5BC1C6C8235F,
        GROUP_NAME,
        "count_rust_a_z_a_z_14fd5bc1c6c8235f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14fd5bc1c6c8235f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14fd5bc1c6c8235f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14fd5bc1c6c8235f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14fd5bc1c6c8235f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14fd5bc1c6c8235f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14fd5bc1c6c8235f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14fd5bc1c6c8235f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14fd5bc1c6c8235f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14fd5bc1c6c8235f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14fd5bc1c6c8235f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14fd5bc1c6c8235f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14fd5bc1c6c8235f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14fd5bc1c6c8235f)]
    fn rust_14fd5bc1c6c8235f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14fd5bc1c6c8235f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14fd5bc1c6c8235f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14FD5BC1C6C8235F,
        GROUP_NAME,
        "count_rust_a_z_a_z_14fd5bc1c6c8235f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14fd5bc1c6c8235f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14fd5bc1c6c8235f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14fd5bc1c6c8235f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14fd5bc1c6c8235f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14fd5bc1c6c8235f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14fd5bc1c6c8235f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14fd5bc1c6c8235f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14fd5bc1c6c8235f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14fd5bc1c6c8235f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14fd5bc1c6c8235f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14fd5bc1c6c8235f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14fd5bc1c6c8235f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14fd5bc1c6c8235f)]
    fn reference_14fd5bc1c6c8235f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14fd5bc1c6c8235f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9608b14a8bdced52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9608B14A8BDCED52,
        GROUP_NAME,
        "count_pcre_bge_e5_uae_gte_9608b14a8bdced52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9608b14a8bdced52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9608b14a8bdced52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9608b14a8bdced52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9608b14a8bdced52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9608b14a8bdced52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9608b14a8bdced52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9608b14a8bdced52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9608b14a8bdced52)]
    #[bench::space_run(args = (8usize), setup = setup_native_9608b14a8bdced52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9608b14a8bdced52)]
    #[bench::alternating(args = (10usize), setup = setup_native_9608b14a8bdced52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9608b14a8bdced52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9608b14a8bdced52)]
    fn native_9608b14a8bdced52(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9608b14a8bdced52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9608b14a8bdced52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9608B14A8BDCED52,
        GROUP_NAME,
        "count_rust_bge_e5_uae_gte_9608b14a8bdced52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9608b14a8bdced52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9608b14a8bdced52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9608b14a8bdced52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9608b14a8bdced52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9608b14a8bdced52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9608b14a8bdced52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9608b14a8bdced52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9608b14a8bdced52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9608b14a8bdced52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9608b14a8bdced52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9608b14a8bdced52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9608b14a8bdced52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9608b14a8bdced52)]
    fn rust_9608b14a8bdced52(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9608b14a8bdced52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9608b14a8bdced52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9608B14A8BDCED52,
        GROUP_NAME,
        "count_rust_bge_e5_uae_gte_9608b14a8bdced52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9608b14a8bdced52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9608b14a8bdced52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9608b14a8bdced52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9608b14a8bdced52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9608b14a8bdced52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9608b14a8bdced52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9608b14a8bdced52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9608b14a8bdced52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9608b14a8bdced52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9608b14a8bdced52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9608b14a8bdced52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9608b14a8bdced52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9608b14a8bdced52)]
    fn reference_9608b14a8bdced52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9608b14a8bdced52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df59ea885307e2f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF59EA885307E2F9,
        GROUP_NAME,
        "count_pcre_pattern_df59ea885307e2f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df59ea885307e2f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df59ea885307e2f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df59ea885307e2f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df59ea885307e2f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df59ea885307e2f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df59ea885307e2f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df59ea885307e2f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df59ea885307e2f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_df59ea885307e2f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df59ea885307e2f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_df59ea885307e2f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df59ea885307e2f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df59ea885307e2f9)]
    fn native_df59ea885307e2f9(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df59ea885307e2f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df59ea885307e2f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF59EA885307E2F9,
        GROUP_NAME,
        "count_rust_pattern_df59ea885307e2f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df59ea885307e2f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df59ea885307e2f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df59ea885307e2f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df59ea885307e2f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df59ea885307e2f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df59ea885307e2f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df59ea885307e2f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df59ea885307e2f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df59ea885307e2f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df59ea885307e2f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df59ea885307e2f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df59ea885307e2f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df59ea885307e2f9)]
    fn rust_df59ea885307e2f9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df59ea885307e2f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df59ea885307e2f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF59EA885307E2F9,
        GROUP_NAME,
        "count_rust_pattern_df59ea885307e2f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df59ea885307e2f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df59ea885307e2f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df59ea885307e2f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df59ea885307e2f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df59ea885307e2f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df59ea885307e2f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df59ea885307e2f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df59ea885307e2f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df59ea885307e2f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df59ea885307e2f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df59ea885307e2f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df59ea885307e2f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df59ea885307e2f9)]
    fn reference_df59ea885307e2f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df59ea885307e2f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ecec293cf7e7a83c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECEC293CF7E7A83C,
        GROUP_NAME,
        "count_pcre_pattern_ecec293cf7e7a83c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ecec293cf7e7a83c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ecec293cf7e7a83c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ecec293cf7e7a83c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ecec293cf7e7a83c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ecec293cf7e7a83c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ecec293cf7e7a83c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ecec293cf7e7a83c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ecec293cf7e7a83c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ecec293cf7e7a83c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ecec293cf7e7a83c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ecec293cf7e7a83c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ecec293cf7e7a83c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ecec293cf7e7a83c)]
    fn native_ecec293cf7e7a83c(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ecec293cf7e7a83c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecec293cf7e7a83c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECEC293CF7E7A83C,
        GROUP_NAME,
        "count_rust_pattern_ecec293cf7e7a83c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecec293cf7e7a83c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecec293cf7e7a83c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecec293cf7e7a83c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecec293cf7e7a83c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecec293cf7e7a83c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecec293cf7e7a83c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecec293cf7e7a83c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecec293cf7e7a83c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecec293cf7e7a83c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecec293cf7e7a83c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecec293cf7e7a83c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecec293cf7e7a83c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecec293cf7e7a83c)]
    fn rust_ecec293cf7e7a83c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecec293cf7e7a83c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecec293cf7e7a83c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECEC293CF7E7A83C,
        GROUP_NAME,
        "count_rust_pattern_ecec293cf7e7a83c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecec293cf7e7a83c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecec293cf7e7a83c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecec293cf7e7a83c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecec293cf7e7a83c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecec293cf7e7a83c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecec293cf7e7a83c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecec293cf7e7a83c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecec293cf7e7a83c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecec293cf7e7a83c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecec293cf7e7a83c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecec293cf7e7a83c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecec293cf7e7a83c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecec293cf7e7a83c)]
    fn reference_ecec293cf7e7a83c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecec293cf7e7a83c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_119b4c7b1585706c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_119B4C7B1585706C,
        GROUP_NAME,
        "count_pcre_py_pyc_pyd_python_119b4c7b1585706c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_119b4c7b1585706c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_119b4c7b1585706c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_119b4c7b1585706c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_119b4c7b1585706c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_119b4c7b1585706c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_119b4c7b1585706c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_119b4c7b1585706c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_119b4c7b1585706c)]
    #[bench::space_run(args = (8usize), setup = setup_native_119b4c7b1585706c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_119b4c7b1585706c)]
    #[bench::alternating(args = (10usize), setup = setup_native_119b4c7b1585706c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_119b4c7b1585706c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_119b4c7b1585706c)]
    fn native_119b4c7b1585706c(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_119b4c7b1585706c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_119b4c7b1585706c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_119B4C7B1585706C,
        GROUP_NAME,
        "count_rust_py_pyc_pyd_python_119b4c7b1585706c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_119b4c7b1585706c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_119b4c7b1585706c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_119b4c7b1585706c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_119b4c7b1585706c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_119b4c7b1585706c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_119b4c7b1585706c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_119b4c7b1585706c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_119b4c7b1585706c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_119b4c7b1585706c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_119b4c7b1585706c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_119b4c7b1585706c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_119b4c7b1585706c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_119b4c7b1585706c)]
    fn rust_119b4c7b1585706c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_119b4c7b1585706c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_119b4c7b1585706c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_119B4C7B1585706C,
        GROUP_NAME,
        "count_rust_py_pyc_pyd_python_119b4c7b1585706c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_119b4c7b1585706c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_119b4c7b1585706c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_119b4c7b1585706c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_119b4c7b1585706c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_119b4c7b1585706c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_119b4c7b1585706c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_119b4c7b1585706c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_119b4c7b1585706c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_119b4c7b1585706c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_119b4c7b1585706c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_119b4c7b1585706c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_119b4c7b1585706c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_119b4c7b1585706c)]
    fn reference_119b4c7b1585706c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_119b4c7b1585706c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88d6ae8141453a1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_88D6AE8141453A1F,
        GROUP_NAME,
        "count_pcre_ubuntu_kubuntu_arch_linux_88d6ae8141453a1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_88d6ae8141453a1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88d6ae8141453a1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88d6ae8141453a1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88d6ae8141453a1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88d6ae8141453a1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88d6ae8141453a1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88d6ae8141453a1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88d6ae8141453a1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_88d6ae8141453a1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88d6ae8141453a1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_88d6ae8141453a1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88d6ae8141453a1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88d6ae8141453a1f)]
    fn native_88d6ae8141453a1f(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88d6ae8141453a1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88d6ae8141453a1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88D6AE8141453A1F,
        GROUP_NAME,
        "count_rust_ubuntu_kubuntu_arch_linux_88d6ae8141453a1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88d6ae8141453a1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88d6ae8141453a1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88d6ae8141453a1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88d6ae8141453a1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88d6ae8141453a1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88d6ae8141453a1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88d6ae8141453a1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88d6ae8141453a1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88d6ae8141453a1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88d6ae8141453a1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88d6ae8141453a1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88d6ae8141453a1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88d6ae8141453a1f)]
    fn rust_88d6ae8141453a1f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88d6ae8141453a1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88d6ae8141453a1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88D6AE8141453A1F,
        GROUP_NAME,
        "count_rust_ubuntu_kubuntu_arch_linux_88d6ae8141453a1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88d6ae8141453a1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88d6ae8141453a1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88d6ae8141453a1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88d6ae8141453a1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88d6ae8141453a1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88d6ae8141453a1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88d6ae8141453a1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88d6ae8141453a1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88d6ae8141453a1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88d6ae8141453a1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88d6ae8141453a1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88d6ae8141453a1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88d6ae8141453a1f)]
    fn reference_88d6ae8141453a1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88d6ae8141453a1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93607394e468073f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93607394E468073F,
        GROUP_NAME,
        "count_pcre_0_9a_f_nip_93607394e468073f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93607394e468073f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93607394e468073f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93607394e468073f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93607394e468073f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93607394e468073f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93607394e468073f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93607394e468073f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93607394e468073f)]
    #[bench::space_run(args = (8usize), setup = setup_native_93607394e468073f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93607394e468073f)]
    #[bench::alternating(args = (10usize), setup = setup_native_93607394e468073f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93607394e468073f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93607394e468073f)]
    fn native_93607394e468073f(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93607394e468073f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93607394e468073f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93607394E468073F,
        GROUP_NAME,
        "count_rust_0_9a_f_nip_93607394e468073f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93607394e468073f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93607394e468073f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93607394e468073f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93607394e468073f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93607394e468073f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93607394e468073f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93607394e468073f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93607394e468073f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93607394e468073f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93607394e468073f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93607394e468073f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93607394e468073f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93607394e468073f)]
    fn rust_93607394e468073f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93607394e468073f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93607394e468073f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93607394E468073F,
        GROUP_NAME,
        "count_rust_0_9a_f_nip_93607394e468073f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93607394e468073f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93607394e468073f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93607394e468073f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93607394e468073f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93607394e468073f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93607394e468073f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93607394e468073f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93607394e468073f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93607394e468073f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93607394e468073f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93607394e468073f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93607394e468073f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93607394e468073f)]
    fn reference_93607394e468073f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93607394e468073f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f027e47f0826d0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F027E47F0826D0C,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_3f027e47f0826d0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f027e47f0826d0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f027e47f0826d0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f027e47f0826d0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f027e47f0826d0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f027e47f0826d0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f027e47f0826d0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f027e47f0826d0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f027e47f0826d0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f027e47f0826d0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f027e47f0826d0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f027e47f0826d0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f027e47f0826d0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f027e47f0826d0c)]
    fn native_3f027e47f0826d0c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f027e47f0826d0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f027e47f0826d0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F027E47F0826D0C,
        GROUP_NAME,
        "count_rust_a_z0_9_a_3f027e47f0826d0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f027e47f0826d0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f027e47f0826d0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f027e47f0826d0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f027e47f0826d0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f027e47f0826d0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f027e47f0826d0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f027e47f0826d0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f027e47f0826d0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f027e47f0826d0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f027e47f0826d0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f027e47f0826d0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f027e47f0826d0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f027e47f0826d0c)]
    fn rust_3f027e47f0826d0c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f027e47f0826d0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f027e47f0826d0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F027E47F0826D0C,
        GROUP_NAME,
        "count_rust_a_z0_9_a_3f027e47f0826d0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f027e47f0826d0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f027e47f0826d0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f027e47f0826d0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f027e47f0826d0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f027e47f0826d0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f027e47f0826d0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f027e47f0826d0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f027e47f0826d0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f027e47f0826d0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f027e47f0826d0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f027e47f0826d0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f027e47f0826d0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f027e47f0826d0c)]
    fn reference_3f027e47f0826d0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f027e47f0826d0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_252becc1af907fdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_252BECC1AF907FDB,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_252becc1af907fdb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_252becc1af907fdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_252becc1af907fdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_252becc1af907fdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_252becc1af907fdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_252becc1af907fdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_252becc1af907fdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_252becc1af907fdb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_252becc1af907fdb)]
    #[bench::space_run(args = (8usize), setup = setup_native_252becc1af907fdb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_252becc1af907fdb)]
    #[bench::alternating(args = (10usize), setup = setup_native_252becc1af907fdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_252becc1af907fdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_252becc1af907fdb)]
    fn native_252becc1af907fdb(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_252becc1af907fdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_252becc1af907fdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_252BECC1AF907FDB,
        GROUP_NAME,
        "count_rust_a_z0_9_a_252becc1af907fdb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_252becc1af907fdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_252becc1af907fdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_252becc1af907fdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_252becc1af907fdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_252becc1af907fdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_252becc1af907fdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_252becc1af907fdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_252becc1af907fdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_252becc1af907fdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_252becc1af907fdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_252becc1af907fdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_252becc1af907fdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_252becc1af907fdb)]
    fn rust_252becc1af907fdb(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_252becc1af907fdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_252becc1af907fdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_252BECC1AF907FDB,
        GROUP_NAME,
        "count_rust_a_z0_9_a_252becc1af907fdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_252becc1af907fdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_252becc1af907fdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_252becc1af907fdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_252becc1af907fdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_252becc1af907fdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_252becc1af907fdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_252becc1af907fdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_252becc1af907fdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_252becc1af907fdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_252becc1af907fdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_252becc1af907fdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_252becc1af907fdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_252becc1af907fdb)]
    fn reference_252becc1af907fdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_252becc1af907fdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c25291493aa10b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C25291493AA10B9,
        GROUP_NAME,
        "count_rust_r_n_from_3c25291493aa10b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c25291493aa10b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c25291493aa10b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c25291493aa10b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c25291493aa10b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c25291493aa10b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c25291493aa10b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c25291493aa10b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c25291493aa10b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c25291493aa10b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c25291493aa10b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c25291493aa10b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c25291493aa10b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c25291493aa10b9)]
    fn rust_3c25291493aa10b9(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c25291493aa10b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c25291493aa10b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C25291493AA10B9,
        GROUP_NAME,
        "count_rust_r_n_from_3c25291493aa10b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c25291493aa10b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c25291493aa10b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c25291493aa10b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c25291493aa10b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c25291493aa10b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c25291493aa10b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c25291493aa10b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c25291493aa10b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c25291493aa10b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c25291493aa10b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c25291493aa10b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c25291493aa10b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c25291493aa10b9)]
    fn reference_3c25291493aa10b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c25291493aa10b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_207c5904b9e9f981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_207C5904B9E9F981,
        GROUP_NAME,
        "count_pcre_p_page_id_cat_207c5904b9e9f981"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_207c5904b9e9f981)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_207c5904b9e9f981)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_207c5904b9e9f981)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_207c5904b9e9f981)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_207c5904b9e9f981)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_207c5904b9e9f981)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_207c5904b9e9f981)]
    #[bench::zero_run(args = (7usize), setup = setup_native_207c5904b9e9f981)]
    #[bench::space_run(args = (8usize), setup = setup_native_207c5904b9e9f981)]
    #[bench::newline_run(args = (9usize), setup = setup_native_207c5904b9e9f981)]
    #[bench::alternating(args = (10usize), setup = setup_native_207c5904b9e9f981)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_207c5904b9e9f981)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_207c5904b9e9f981)]
    fn native_207c5904b9e9f981(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_207c5904b9e9f981"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_207c5904b9e9f981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_207C5904B9E9F981,
        GROUP_NAME,
        "count_rust_p_page_id_cat_207c5904b9e9f981"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_207c5904b9e9f981)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_207c5904b9e9f981)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_207c5904b9e9f981)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_207c5904b9e9f981)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_207c5904b9e9f981)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_207c5904b9e9f981)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_207c5904b9e9f981)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_207c5904b9e9f981)]
    #[bench::space_run(args = (8usize), setup = setup_rust_207c5904b9e9f981)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_207c5904b9e9f981)]
    #[bench::alternating(args = (10usize), setup = setup_rust_207c5904b9e9f981)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_207c5904b9e9f981)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_207c5904b9e9f981)]
    fn rust_207c5904b9e9f981(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_207c5904b9e9f981"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_207c5904b9e9f981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_207C5904B9E9F981,
        GROUP_NAME,
        "count_rust_p_page_id_cat_207c5904b9e9f981"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_207c5904b9e9f981)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_207c5904b9e9f981)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_207c5904b9e9f981)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_207c5904b9e9f981)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_207c5904b9e9f981)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_207c5904b9e9f981)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_207c5904b9e9f981)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_207c5904b9e9f981)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_207c5904b9e9f981)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_207c5904b9e9f981)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_207c5904b9e9f981)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_207c5904b9e9f981)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_207c5904b9e9f981)]
    fn reference_207c5904b9e9f981(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_207c5904b9e9f981"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3954863f1aadb927(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3954863F1AADB927,
        GROUP_NAME,
        "count_pcre_int_float_bool_string_3954863f1aadb927"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3954863f1aadb927)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3954863f1aadb927)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3954863f1aadb927)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3954863f1aadb927)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3954863f1aadb927)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3954863f1aadb927)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3954863f1aadb927)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3954863f1aadb927)]
    #[bench::space_run(args = (8usize), setup = setup_native_3954863f1aadb927)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3954863f1aadb927)]
    #[bench::alternating(args = (10usize), setup = setup_native_3954863f1aadb927)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3954863f1aadb927)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3954863f1aadb927)]
    fn native_3954863f1aadb927(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3954863f1aadb927"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3954863f1aadb927(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3954863F1AADB927,
        GROUP_NAME,
        "count_rust_int_float_bool_string_3954863f1aadb927"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3954863f1aadb927)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3954863f1aadb927)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3954863f1aadb927)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3954863f1aadb927)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3954863f1aadb927)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3954863f1aadb927)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3954863f1aadb927)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3954863f1aadb927)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3954863f1aadb927)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3954863f1aadb927)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3954863f1aadb927)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3954863f1aadb927)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3954863f1aadb927)]
    fn rust_3954863f1aadb927(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3954863f1aadb927"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3954863f1aadb927(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3954863F1AADB927,
        GROUP_NAME,
        "count_rust_int_float_bool_string_3954863f1aadb927"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3954863f1aadb927)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3954863f1aadb927)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3954863f1aadb927)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3954863f1aadb927)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3954863f1aadb927)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3954863f1aadb927)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3954863f1aadb927)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3954863f1aadb927)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3954863f1aadb927)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3954863f1aadb927)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3954863f1aadb927)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3954863f1aadb927)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3954863f1aadb927)]
    fn reference_3954863f1aadb927(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3954863f1aadb927"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54b80f2c56ef4bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54B80F2C56EF4BC8,
        GROUP_NAME,
        "count_pcre_0_0_9_54b80f2c56ef4bc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54b80f2c56ef4bc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54b80f2c56ef4bc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54b80f2c56ef4bc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54b80f2c56ef4bc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54b80f2c56ef4bc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54b80f2c56ef4bc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54b80f2c56ef4bc8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54b80f2c56ef4bc8)]
    #[bench::space_run(args = (8usize), setup = setup_native_54b80f2c56ef4bc8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54b80f2c56ef4bc8)]
    #[bench::alternating(args = (10usize), setup = setup_native_54b80f2c56ef4bc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54b80f2c56ef4bc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54b80f2c56ef4bc8)]
    fn native_54b80f2c56ef4bc8(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54b80f2c56ef4bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54b80f2c56ef4bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_54B80F2C56EF4BC8, GROUP_NAME, "count_rust_0_0_9_54b80f2c56ef4bc8")]
    #[bench::empty(args = (0usize), setup = setup_rust_54b80f2c56ef4bc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54b80f2c56ef4bc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54b80f2c56ef4bc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54b80f2c56ef4bc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54b80f2c56ef4bc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54b80f2c56ef4bc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54b80f2c56ef4bc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54b80f2c56ef4bc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54b80f2c56ef4bc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54b80f2c56ef4bc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54b80f2c56ef4bc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54b80f2c56ef4bc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54b80f2c56ef4bc8)]
    fn rust_54b80f2c56ef4bc8(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54b80f2c56ef4bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54b80f2c56ef4bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54B80F2C56EF4BC8,
        GROUP_NAME,
        "count_rust_0_0_9_54b80f2c56ef4bc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54b80f2c56ef4bc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54b80f2c56ef4bc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54b80f2c56ef4bc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54b80f2c56ef4bc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54b80f2c56ef4bc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54b80f2c56ef4bc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54b80f2c56ef4bc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54b80f2c56ef4bc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54b80f2c56ef4bc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54b80f2c56ef4bc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54b80f2c56ef4bc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54b80f2c56ef4bc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54b80f2c56ef4bc8)]
    fn reference_54b80f2c56ef4bc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54b80f2c56ef4bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_120c0715c99c769a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_120C0715C99C769A,
        GROUP_NAME,
        "count_pcre_feed_rss_120c0715c99c769a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_120c0715c99c769a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_120c0715c99c769a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_120c0715c99c769a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_120c0715c99c769a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_120c0715c99c769a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_120c0715c99c769a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_120c0715c99c769a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_120c0715c99c769a)]
    #[bench::space_run(args = (8usize), setup = setup_native_120c0715c99c769a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_120c0715c99c769a)]
    #[bench::alternating(args = (10usize), setup = setup_native_120c0715c99c769a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_120c0715c99c769a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_120c0715c99c769a)]
    fn native_120c0715c99c769a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_120c0715c99c769a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_120c0715c99c769a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_120C0715C99C769A,
        GROUP_NAME,
        "count_rust_feed_rss_120c0715c99c769a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_120c0715c99c769a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_120c0715c99c769a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_120c0715c99c769a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_120c0715c99c769a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_120c0715c99c769a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_120c0715c99c769a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_120c0715c99c769a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_120c0715c99c769a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_120c0715c99c769a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_120c0715c99c769a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_120c0715c99c769a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_120c0715c99c769a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_120c0715c99c769a)]
    fn rust_120c0715c99c769a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_120c0715c99c769a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_120c0715c99c769a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_120C0715C99C769A,
        GROUP_NAME,
        "count_rust_feed_rss_120c0715c99c769a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_120c0715c99c769a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_120c0715c99c769a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_120c0715c99c769a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_120c0715c99c769a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_120c0715c99c769a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_120c0715c99c769a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_120c0715c99c769a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_120c0715c99c769a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_120c0715c99c769a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_120c0715c99c769a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_120c0715c99c769a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_120c0715c99c769a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_120c0715c99c769a)]
    fn reference_120c0715c99c769a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_120c0715c99c769a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff988e220f147249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF988E220F147249,
        GROUP_NAME,
        "count_pcre_5b_5d_ff988e220f147249"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff988e220f147249)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff988e220f147249)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff988e220f147249)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff988e220f147249)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff988e220f147249)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff988e220f147249)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff988e220f147249)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff988e220f147249)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff988e220f147249)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff988e220f147249)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff988e220f147249)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff988e220f147249)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff988e220f147249)]
    fn native_ff988e220f147249(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff988e220f147249"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff988e220f147249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FF988E220F147249, GROUP_NAME, "count_rust_5b_5d_ff988e220f147249")]
    #[bench::empty(args = (0usize), setup = setup_rust_ff988e220f147249)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff988e220f147249)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff988e220f147249)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff988e220f147249)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff988e220f147249)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff988e220f147249)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff988e220f147249)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff988e220f147249)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff988e220f147249)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff988e220f147249)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff988e220f147249)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff988e220f147249)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff988e220f147249)]
    fn rust_ff988e220f147249(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff988e220f147249"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff988e220f147249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF988E220F147249,
        GROUP_NAME,
        "count_rust_5b_5d_ff988e220f147249"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff988e220f147249)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff988e220f147249)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff988e220f147249)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff988e220f147249)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff988e220f147249)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff988e220f147249)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff988e220f147249)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff988e220f147249)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff988e220f147249)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff988e220f147249)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff988e220f147249)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff988e220f147249)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff988e220f147249)]
    fn reference_ff988e220f147249(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff988e220f147249"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5a0842e2e5ee2d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5A0842E2E5EE2D9,
        GROUP_NAME,
        "count_pcre_composer_composer_phar_e5a0842e2e5ee2d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5a0842e2e5ee2d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5a0842e2e5ee2d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5a0842e2e5ee2d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5a0842e2e5ee2d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5a0842e2e5ee2d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5a0842e2e5ee2d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5a0842e2e5ee2d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5a0842e2e5ee2d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5a0842e2e5ee2d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5a0842e2e5ee2d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5a0842e2e5ee2d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5a0842e2e5ee2d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5a0842e2e5ee2d9)]
    fn native_e5a0842e2e5ee2d9(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5a0842e2e5ee2d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5a0842e2e5ee2d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5A0842E2E5EE2D9,
        GROUP_NAME,
        "count_rust_composer_composer_phar_e5a0842e2e5ee2d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5a0842e2e5ee2d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5a0842e2e5ee2d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5a0842e2e5ee2d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5a0842e2e5ee2d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5a0842e2e5ee2d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5a0842e2e5ee2d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5a0842e2e5ee2d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5a0842e2e5ee2d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5a0842e2e5ee2d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5a0842e2e5ee2d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5a0842e2e5ee2d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5a0842e2e5ee2d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5a0842e2e5ee2d9)]
    fn rust_e5a0842e2e5ee2d9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5a0842e2e5ee2d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5a0842e2e5ee2d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5A0842E2E5EE2D9,
        GROUP_NAME,
        "count_rust_composer_composer_phar_e5a0842e2e5ee2d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5a0842e2e5ee2d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5a0842e2e5ee2d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5a0842e2e5ee2d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5a0842e2e5ee2d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5a0842e2e5ee2d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5a0842e2e5ee2d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5a0842e2e5ee2d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5a0842e2e5ee2d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5a0842e2e5ee2d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5a0842e2e5ee2d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5a0842e2e5ee2d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5a0842e2e5ee2d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5a0842e2e5ee2d9)]
    fn reference_e5a0842e2e5ee2d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5a0842e2e5ee2d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7604ac691a734c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7604AC691A734C8,
        GROUP_NAME,
        "count_pcre_dependency_requirement_f7604ac691a734c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7604ac691a734c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7604ac691a734c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7604ac691a734c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7604ac691a734c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7604ac691a734c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7604ac691a734c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7604ac691a734c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7604ac691a734c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7604ac691a734c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7604ac691a734c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7604ac691a734c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7604ac691a734c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7604ac691a734c8)]
    fn native_f7604ac691a734c8(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7604ac691a734c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7604ac691a734c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7604AC691A734C8,
        GROUP_NAME,
        "count_rust_dependency_requirement_f7604ac691a734c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7604ac691a734c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7604ac691a734c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7604ac691a734c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7604ac691a734c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7604ac691a734c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7604ac691a734c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7604ac691a734c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7604ac691a734c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7604ac691a734c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7604ac691a734c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7604ac691a734c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7604ac691a734c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7604ac691a734c8)]
    fn rust_f7604ac691a734c8(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7604ac691a734c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7604ac691a734c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7604AC691A734C8,
        GROUP_NAME,
        "count_rust_dependency_requirement_f7604ac691a734c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7604ac691a734c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7604ac691a734c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7604ac691a734c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7604ac691a734c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7604ac691a734c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7604ac691a734c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7604ac691a734c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7604ac691a734c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7604ac691a734c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7604ac691a734c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7604ac691a734c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7604ac691a734c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7604ac691a734c8)]
    fn reference_f7604ac691a734c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7604ac691a734c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2616c6a5fa42e3f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2616C6A5FA42E3F2,
        GROUP_NAME,
        "count_pcre_r_n_n_r_2616c6a5fa42e3f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2616c6a5fa42e3f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2616c6a5fa42e3f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2616c6a5fa42e3f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2616c6a5fa42e3f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2616c6a5fa42e3f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2616c6a5fa42e3f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2616c6a5fa42e3f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2616c6a5fa42e3f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_2616c6a5fa42e3f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2616c6a5fa42e3f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_2616c6a5fa42e3f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2616c6a5fa42e3f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2616c6a5fa42e3f2)]
    fn native_2616c6a5fa42e3f2(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2616c6a5fa42e3f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2616c6a5fa42e3f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2616C6A5FA42E3F2,
        GROUP_NAME,
        "count_rust_r_n_n_r_2616c6a5fa42e3f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2616c6a5fa42e3f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2616c6a5fa42e3f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2616c6a5fa42e3f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2616c6a5fa42e3f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2616c6a5fa42e3f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2616c6a5fa42e3f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2616c6a5fa42e3f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2616c6a5fa42e3f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2616c6a5fa42e3f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2616c6a5fa42e3f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2616c6a5fa42e3f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2616c6a5fa42e3f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2616c6a5fa42e3f2)]
    fn rust_2616c6a5fa42e3f2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2616c6a5fa42e3f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2616c6a5fa42e3f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2616C6A5FA42E3F2,
        GROUP_NAME,
        "count_rust_r_n_n_r_2616c6a5fa42e3f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2616c6a5fa42e3f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2616c6a5fa42e3f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2616c6a5fa42e3f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2616c6a5fa42e3f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2616c6a5fa42e3f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2616c6a5fa42e3f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2616c6a5fa42e3f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2616c6a5fa42e3f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2616c6a5fa42e3f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2616c6a5fa42e3f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2616c6a5fa42e3f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2616c6a5fa42e3f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2616c6a5fa42e3f2)]
    fn reference_2616c6a5fa42e3f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2616c6a5fa42e3f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb7c14083f91d860(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB7C14083F91D860,
        GROUP_NAME,
        "count_pcre_r_n_n_r_fb7c14083f91d860"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb7c14083f91d860)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb7c14083f91d860)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb7c14083f91d860)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb7c14083f91d860)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb7c14083f91d860)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb7c14083f91d860)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb7c14083f91d860)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb7c14083f91d860)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb7c14083f91d860)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb7c14083f91d860)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb7c14083f91d860)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb7c14083f91d860)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb7c14083f91d860)]
    fn native_fb7c14083f91d860(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb7c14083f91d860"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb7c14083f91d860(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB7C14083F91D860,
        GROUP_NAME,
        "count_rust_r_n_n_r_fb7c14083f91d860"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb7c14083f91d860)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb7c14083f91d860)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb7c14083f91d860)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb7c14083f91d860)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb7c14083f91d860)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb7c14083f91d860)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb7c14083f91d860)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb7c14083f91d860)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb7c14083f91d860)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb7c14083f91d860)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb7c14083f91d860)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb7c14083f91d860)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb7c14083f91d860)]
    fn rust_fb7c14083f91d860(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb7c14083f91d860"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb7c14083f91d860(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB7C14083F91D860,
        GROUP_NAME,
        "count_rust_r_n_n_r_fb7c14083f91d860"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb7c14083f91d860)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb7c14083f91d860)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb7c14083f91d860)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb7c14083f91d860)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb7c14083f91d860)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb7c14083f91d860)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb7c14083f91d860)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb7c14083f91d860)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb7c14083f91d860)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb7c14083f91d860)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb7c14083f91d860)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb7c14083f91d860)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb7c14083f91d860)]
    fn reference_fb7c14083f91d860(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb7c14083f91d860"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0caf8fa354b3334a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CAF8FA354B3334A,
        GROUP_NAME,
        "count_pcre_share_info_man_0caf8fa354b3334a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0caf8fa354b3334a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0caf8fa354b3334a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0caf8fa354b3334a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0caf8fa354b3334a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0caf8fa354b3334a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0caf8fa354b3334a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0caf8fa354b3334a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0caf8fa354b3334a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0caf8fa354b3334a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0caf8fa354b3334a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0caf8fa354b3334a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0caf8fa354b3334a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0caf8fa354b3334a)]
    fn native_0caf8fa354b3334a(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0caf8fa354b3334a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0caf8fa354b3334a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CAF8FA354B3334A,
        GROUP_NAME,
        "count_rust_share_info_man_0caf8fa354b3334a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0caf8fa354b3334a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0caf8fa354b3334a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0caf8fa354b3334a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0caf8fa354b3334a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0caf8fa354b3334a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0caf8fa354b3334a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0caf8fa354b3334a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0caf8fa354b3334a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0caf8fa354b3334a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0caf8fa354b3334a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0caf8fa354b3334a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0caf8fa354b3334a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0caf8fa354b3334a)]
    fn rust_0caf8fa354b3334a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0caf8fa354b3334a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0caf8fa354b3334a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CAF8FA354B3334A,
        GROUP_NAME,
        "count_rust_share_info_man_0caf8fa354b3334a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0caf8fa354b3334a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0caf8fa354b3334a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0caf8fa354b3334a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0caf8fa354b3334a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0caf8fa354b3334a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0caf8fa354b3334a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0caf8fa354b3334a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0caf8fa354b3334a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0caf8fa354b3334a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0caf8fa354b3334a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0caf8fa354b3334a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0caf8fa354b3334a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0caf8fa354b3334a)]
    fn reference_0caf8fa354b3334a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0caf8fa354b3334a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce35a733ad4f389c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE35A733AD4F389C,
        GROUP_NAME,
        "count_pcre_bin_include_libexec_lib_ce35a733ad4f389c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce35a733ad4f389c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce35a733ad4f389c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce35a733ad4f389c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce35a733ad4f389c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce35a733ad4f389c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce35a733ad4f389c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce35a733ad4f389c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce35a733ad4f389c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce35a733ad4f389c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce35a733ad4f389c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce35a733ad4f389c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce35a733ad4f389c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce35a733ad4f389c)]
    fn native_ce35a733ad4f389c(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce35a733ad4f389c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce35a733ad4f389c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE35A733AD4F389C,
        GROUP_NAME,
        "count_rust_bin_include_libexec_lib_ce35a733ad4f389c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce35a733ad4f389c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce35a733ad4f389c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce35a733ad4f389c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce35a733ad4f389c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce35a733ad4f389c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce35a733ad4f389c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce35a733ad4f389c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce35a733ad4f389c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce35a733ad4f389c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce35a733ad4f389c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce35a733ad4f389c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce35a733ad4f389c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce35a733ad4f389c)]
    fn rust_ce35a733ad4f389c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce35a733ad4f389c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce35a733ad4f389c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE35A733AD4F389C,
        GROUP_NAME,
        "count_rust_bin_include_libexec_lib_ce35a733ad4f389c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce35a733ad4f389c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce35a733ad4f389c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce35a733ad4f389c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce35a733ad4f389c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce35a733ad4f389c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce35a733ad4f389c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce35a733ad4f389c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce35a733ad4f389c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce35a733ad4f389c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce35a733ad4f389c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce35a733ad4f389c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce35a733ad4f389c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce35a733ad4f389c)]
    fn reference_ce35a733ad4f389c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce35a733ad4f389c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_731e38d125c11154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_731E38D125C11154,
        GROUP_NAME,
        "count_pcre_algp_v_0_9_731e38d125c11154"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_731e38d125c11154)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_731e38d125c11154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_731e38d125c11154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_731e38d125c11154)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_731e38d125c11154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_731e38d125c11154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_731e38d125c11154)]
    #[bench::zero_run(args = (7usize), setup = setup_native_731e38d125c11154)]
    #[bench::space_run(args = (8usize), setup = setup_native_731e38d125c11154)]
    #[bench::newline_run(args = (9usize), setup = setup_native_731e38d125c11154)]
    #[bench::alternating(args = (10usize), setup = setup_native_731e38d125c11154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_731e38d125c11154)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_731e38d125c11154)]
    fn native_731e38d125c11154(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_731e38d125c11154"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_731e38d125c11154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_731E38D125C11154,
        GROUP_NAME,
        "count_rust_algp_v_0_9_731e38d125c11154"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_731e38d125c11154)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_731e38d125c11154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_731e38d125c11154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_731e38d125c11154)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_731e38d125c11154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_731e38d125c11154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_731e38d125c11154)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_731e38d125c11154)]
    #[bench::space_run(args = (8usize), setup = setup_rust_731e38d125c11154)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_731e38d125c11154)]
    #[bench::alternating(args = (10usize), setup = setup_rust_731e38d125c11154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_731e38d125c11154)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_731e38d125c11154)]
    fn rust_731e38d125c11154(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_731e38d125c11154"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_731e38d125c11154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_731E38D125C11154,
        GROUP_NAME,
        "count_rust_algp_v_0_9_731e38d125c11154"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_731e38d125c11154)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_731e38d125c11154)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_731e38d125c11154)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_731e38d125c11154)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_731e38d125c11154)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_731e38d125c11154)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_731e38d125c11154)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_731e38d125c11154)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_731e38d125c11154)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_731e38d125c11154)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_731e38d125c11154)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_731e38d125c11154)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_731e38d125c11154)]
    fn reference_731e38d125c11154(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_731e38d125c11154"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eaf720ae558b14fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAF720AE558B14FE,
        GROUP_NAME,
        "count_pcre_a_z_2_3_eaf720ae558b14fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eaf720ae558b14fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eaf720ae558b14fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eaf720ae558b14fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eaf720ae558b14fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eaf720ae558b14fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eaf720ae558b14fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eaf720ae558b14fe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eaf720ae558b14fe)]
    #[bench::space_run(args = (8usize), setup = setup_native_eaf720ae558b14fe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eaf720ae558b14fe)]
    #[bench::alternating(args = (10usize), setup = setup_native_eaf720ae558b14fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eaf720ae558b14fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eaf720ae558b14fe)]
    fn native_eaf720ae558b14fe(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eaf720ae558b14fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eaf720ae558b14fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAF720AE558B14FE,
        GROUP_NAME,
        "count_rust_a_z_2_3_eaf720ae558b14fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eaf720ae558b14fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eaf720ae558b14fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eaf720ae558b14fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eaf720ae558b14fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eaf720ae558b14fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eaf720ae558b14fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eaf720ae558b14fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eaf720ae558b14fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eaf720ae558b14fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eaf720ae558b14fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eaf720ae558b14fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eaf720ae558b14fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eaf720ae558b14fe)]
    fn rust_eaf720ae558b14fe(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eaf720ae558b14fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eaf720ae558b14fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAF720AE558B14FE,
        GROUP_NAME,
        "count_rust_a_z_2_3_eaf720ae558b14fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eaf720ae558b14fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eaf720ae558b14fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eaf720ae558b14fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eaf720ae558b14fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eaf720ae558b14fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eaf720ae558b14fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eaf720ae558b14fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eaf720ae558b14fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eaf720ae558b14fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eaf720ae558b14fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eaf720ae558b14fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eaf720ae558b14fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eaf720ae558b14fe)]
    fn reference_eaf720ae558b14fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eaf720ae558b14fe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c11743ee758a6f2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C11743EE758A6F2E,
        GROUP_NAME,
        "count_pcre_1_2_0_3_c11743ee758a6f2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c11743ee758a6f2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c11743ee758a6f2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c11743ee758a6f2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c11743ee758a6f2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c11743ee758a6f2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c11743ee758a6f2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c11743ee758a6f2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c11743ee758a6f2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_c11743ee758a6f2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c11743ee758a6f2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_c11743ee758a6f2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c11743ee758a6f2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c11743ee758a6f2e)]
    fn native_c11743ee758a6f2e(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c11743ee758a6f2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c11743ee758a6f2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C11743EE758A6F2E,
        GROUP_NAME,
        "count_rust_1_2_0_3_c11743ee758a6f2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c11743ee758a6f2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c11743ee758a6f2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c11743ee758a6f2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c11743ee758a6f2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c11743ee758a6f2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c11743ee758a6f2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c11743ee758a6f2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c11743ee758a6f2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c11743ee758a6f2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c11743ee758a6f2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c11743ee758a6f2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c11743ee758a6f2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c11743ee758a6f2e)]
    fn rust_c11743ee758a6f2e(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c11743ee758a6f2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c11743ee758a6f2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C11743EE758A6F2E,
        GROUP_NAME,
        "count_rust_1_2_0_3_c11743ee758a6f2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c11743ee758a6f2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c11743ee758a6f2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c11743ee758a6f2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c11743ee758a6f2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c11743ee758a6f2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c11743ee758a6f2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c11743ee758a6f2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c11743ee758a6f2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c11743ee758a6f2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c11743ee758a6f2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c11743ee758a6f2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c11743ee758a6f2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c11743ee758a6f2e)]
    fn reference_c11743ee758a6f2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c11743ee758a6f2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fb2511b1ba1169a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FB2511B1BA1169A,
        GROUP_NAME,
        "count_pcre_0_5_0_9_4fb2511b1ba1169a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fb2511b1ba1169a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fb2511b1ba1169a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fb2511b1ba1169a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fb2511b1ba1169a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fb2511b1ba1169a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fb2511b1ba1169a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fb2511b1ba1169a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fb2511b1ba1169a)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fb2511b1ba1169a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fb2511b1ba1169a)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fb2511b1ba1169a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fb2511b1ba1169a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fb2511b1ba1169a)]
    fn native_4fb2511b1ba1169a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fb2511b1ba1169a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fb2511b1ba1169a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FB2511B1BA1169A,
        GROUP_NAME,
        "count_rust_0_5_0_9_4fb2511b1ba1169a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fb2511b1ba1169a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fb2511b1ba1169a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fb2511b1ba1169a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fb2511b1ba1169a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fb2511b1ba1169a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fb2511b1ba1169a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fb2511b1ba1169a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fb2511b1ba1169a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fb2511b1ba1169a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fb2511b1ba1169a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fb2511b1ba1169a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fb2511b1ba1169a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fb2511b1ba1169a)]
    fn rust_4fb2511b1ba1169a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fb2511b1ba1169a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fb2511b1ba1169a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FB2511B1BA1169A,
        GROUP_NAME,
        "count_rust_0_5_0_9_4fb2511b1ba1169a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fb2511b1ba1169a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fb2511b1ba1169a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fb2511b1ba1169a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fb2511b1ba1169a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fb2511b1ba1169a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fb2511b1ba1169a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fb2511b1ba1169a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fb2511b1ba1169a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fb2511b1ba1169a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fb2511b1ba1169a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fb2511b1ba1169a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fb2511b1ba1169a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fb2511b1ba1169a)]
    fn reference_4fb2511b1ba1169a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fb2511b1ba1169a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a0ffc7c7903c0f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A0FFC7C7903C0F1,
        GROUP_NAME,
        "count_pcre_a_za_z_a_3a0ffc7c7903c0f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a0ffc7c7903c0f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a0ffc7c7903c0f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a0ffc7c7903c0f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a0ffc7c7903c0f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a0ffc7c7903c0f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a0ffc7c7903c0f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a0ffc7c7903c0f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a0ffc7c7903c0f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a0ffc7c7903c0f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a0ffc7c7903c0f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a0ffc7c7903c0f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a0ffc7c7903c0f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a0ffc7c7903c0f1)]
    fn native_3a0ffc7c7903c0f1(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a0ffc7c7903c0f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a0ffc7c7903c0f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A0FFC7C7903C0F1,
        GROUP_NAME,
        "count_rust_a_za_z_a_3a0ffc7c7903c0f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a0ffc7c7903c0f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a0ffc7c7903c0f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a0ffc7c7903c0f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a0ffc7c7903c0f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a0ffc7c7903c0f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a0ffc7c7903c0f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a0ffc7c7903c0f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a0ffc7c7903c0f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a0ffc7c7903c0f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a0ffc7c7903c0f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a0ffc7c7903c0f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a0ffc7c7903c0f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a0ffc7c7903c0f1)]
    fn rust_3a0ffc7c7903c0f1(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a0ffc7c7903c0f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a0ffc7c7903c0f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A0FFC7C7903C0F1,
        GROUP_NAME,
        "count_rust_a_za_z_a_3a0ffc7c7903c0f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a0ffc7c7903c0f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a0ffc7c7903c0f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a0ffc7c7903c0f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a0ffc7c7903c0f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a0ffc7c7903c0f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a0ffc7c7903c0f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a0ffc7c7903c0f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a0ffc7c7903c0f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a0ffc7c7903c0f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a0ffc7c7903c0f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a0ffc7c7903c0f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a0ffc7c7903c0f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a0ffc7c7903c0f1)]
    fn reference_3a0ffc7c7903c0f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a0ffc7c7903c0f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab241296254c8855(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AB241296254C8855,
        GROUP_NAME,
        "count_pcre_p_version_0_9_ab241296254c8855"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ab241296254c8855)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab241296254c8855)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab241296254c8855)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab241296254c8855)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab241296254c8855)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab241296254c8855)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab241296254c8855)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab241296254c8855)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab241296254c8855)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab241296254c8855)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab241296254c8855)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab241296254c8855)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab241296254c8855)]
    fn native_ab241296254c8855(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab241296254c8855"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab241296254c8855(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB241296254C8855,
        GROUP_NAME,
        "count_rust_p_version_0_9_ab241296254c8855"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab241296254c8855)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab241296254c8855)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab241296254c8855)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab241296254c8855)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab241296254c8855)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab241296254c8855)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab241296254c8855)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab241296254c8855)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab241296254c8855)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab241296254c8855)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab241296254c8855)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab241296254c8855)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab241296254c8855)]
    fn rust_ab241296254c8855(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab241296254c8855"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab241296254c8855(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB241296254C8855,
        GROUP_NAME,
        "count_rust_p_version_0_9_ab241296254c8855"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab241296254c8855)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab241296254c8855)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab241296254c8855)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab241296254c8855)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab241296254c8855)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab241296254c8855)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab241296254c8855)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab241296254c8855)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab241296254c8855)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab241296254c8855)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab241296254c8855)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab241296254c8855)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab241296254c8855)]
    fn reference_ab241296254c8855(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab241296254c8855"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a33fffffc069bb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A33FFFFFC069BB2,
        GROUP_NAME,
        "count_pcre_0_9_4_0_2a33fffffc069bb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a33fffffc069bb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a33fffffc069bb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a33fffffc069bb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a33fffffc069bb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a33fffffc069bb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a33fffffc069bb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a33fffffc069bb2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a33fffffc069bb2)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a33fffffc069bb2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a33fffffc069bb2)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a33fffffc069bb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a33fffffc069bb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a33fffffc069bb2)]
    fn native_2a33fffffc069bb2(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a33fffffc069bb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a33fffffc069bb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A33FFFFFC069BB2,
        GROUP_NAME,
        "count_rust_0_9_4_0_2a33fffffc069bb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a33fffffc069bb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a33fffffc069bb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a33fffffc069bb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a33fffffc069bb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a33fffffc069bb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a33fffffc069bb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a33fffffc069bb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a33fffffc069bb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a33fffffc069bb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a33fffffc069bb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a33fffffc069bb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a33fffffc069bb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a33fffffc069bb2)]
    fn rust_2a33fffffc069bb2(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a33fffffc069bb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a33fffffc069bb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A33FFFFFC069BB2,
        GROUP_NAME,
        "count_rust_0_9_4_0_2a33fffffc069bb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a33fffffc069bb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a33fffffc069bb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a33fffffc069bb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a33fffffc069bb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a33fffffc069bb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a33fffffc069bb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a33fffffc069bb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a33fffffc069bb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a33fffffc069bb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a33fffffc069bb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a33fffffc069bb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a33fffffc069bb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a33fffffc069bb2)]
    fn reference_2a33fffffc069bb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a33fffffc069bb2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db1d3a66ac1ab794(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB1D3A66AC1AB794,
        GROUP_NAME,
        "count_pcre_xn_a_za_z0_db1d3a66ac1ab794"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db1d3a66ac1ab794)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db1d3a66ac1ab794)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db1d3a66ac1ab794)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db1d3a66ac1ab794)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db1d3a66ac1ab794)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db1d3a66ac1ab794)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db1d3a66ac1ab794)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db1d3a66ac1ab794)]
    #[bench::space_run(args = (8usize), setup = setup_native_db1d3a66ac1ab794)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db1d3a66ac1ab794)]
    #[bench::alternating(args = (10usize), setup = setup_native_db1d3a66ac1ab794)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db1d3a66ac1ab794)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db1d3a66ac1ab794)]
    fn native_db1d3a66ac1ab794(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db1d3a66ac1ab794"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db1d3a66ac1ab794(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB1D3A66AC1AB794,
        GROUP_NAME,
        "count_rust_xn_a_za_z0_db1d3a66ac1ab794"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db1d3a66ac1ab794)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db1d3a66ac1ab794)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db1d3a66ac1ab794)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db1d3a66ac1ab794)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db1d3a66ac1ab794)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db1d3a66ac1ab794)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db1d3a66ac1ab794)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db1d3a66ac1ab794)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db1d3a66ac1ab794)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db1d3a66ac1ab794)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db1d3a66ac1ab794)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db1d3a66ac1ab794)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db1d3a66ac1ab794)]
    fn rust_db1d3a66ac1ab794(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db1d3a66ac1ab794"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db1d3a66ac1ab794(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB1D3A66AC1AB794,
        GROUP_NAME,
        "count_rust_xn_a_za_z0_db1d3a66ac1ab794"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db1d3a66ac1ab794)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db1d3a66ac1ab794)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db1d3a66ac1ab794)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db1d3a66ac1ab794)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db1d3a66ac1ab794)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db1d3a66ac1ab794)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db1d3a66ac1ab794)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db1d3a66ac1ab794)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db1d3a66ac1ab794)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db1d3a66ac1ab794)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db1d3a66ac1ab794)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db1d3a66ac1ab794)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db1d3a66ac1ab794)]
    fn reference_db1d3a66ac1ab794(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db1d3a66ac1ab794"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ada1eabd896a6fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2ADA1EABD896A6FA,
        GROUP_NAME,
        "count_pcre_1_01_2_2ada1eabd896a6fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ada1eabd896a6fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ada1eabd896a6fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ada1eabd896a6fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ada1eabd896a6fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ada1eabd896a6fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ada1eabd896a6fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ada1eabd896a6fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ada1eabd896a6fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ada1eabd896a6fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ada1eabd896a6fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ada1eabd896a6fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ada1eabd896a6fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ada1eabd896a6fa)]
    fn native_2ada1eabd896a6fa(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ada1eabd896a6fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ada1eabd896a6fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2ADA1EABD896A6FA,
        GROUP_NAME,
        "count_rust_1_01_2_2ada1eabd896a6fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ada1eabd896a6fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ada1eabd896a6fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ada1eabd896a6fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ada1eabd896a6fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ada1eabd896a6fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ada1eabd896a6fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ada1eabd896a6fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ada1eabd896a6fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ada1eabd896a6fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ada1eabd896a6fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ada1eabd896a6fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ada1eabd896a6fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ada1eabd896a6fa)]
    fn rust_2ada1eabd896a6fa(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ada1eabd896a6fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ada1eabd896a6fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2ADA1EABD896A6FA,
        GROUP_NAME,
        "count_rust_1_01_2_2ada1eabd896a6fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ada1eabd896a6fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ada1eabd896a6fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ada1eabd896a6fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ada1eabd896a6fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ada1eabd896a6fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ada1eabd896a6fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ada1eabd896a6fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ada1eabd896a6fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ada1eabd896a6fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ada1eabd896a6fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ada1eabd896a6fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ada1eabd896a6fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ada1eabd896a6fa)]
    fn reference_2ada1eabd896a6fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ada1eabd896a6fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77435c2090602756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77435C2090602756,
        GROUP_NAME,
        "count_pcre_0_9a_fa_f_77435c2090602756"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77435c2090602756)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77435c2090602756)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77435c2090602756)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77435c2090602756)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77435c2090602756)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77435c2090602756)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77435c2090602756)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77435c2090602756)]
    #[bench::space_run(args = (8usize), setup = setup_native_77435c2090602756)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77435c2090602756)]
    #[bench::alternating(args = (10usize), setup = setup_native_77435c2090602756)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77435c2090602756)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77435c2090602756)]
    fn native_77435c2090602756(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77435c2090602756"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77435c2090602756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77435C2090602756,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_77435c2090602756"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77435c2090602756)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77435c2090602756)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77435c2090602756)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77435c2090602756)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77435c2090602756)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77435c2090602756)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77435c2090602756)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77435c2090602756)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77435c2090602756)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77435c2090602756)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77435c2090602756)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77435c2090602756)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77435c2090602756)]
    fn rust_77435c2090602756(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77435c2090602756"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77435c2090602756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77435C2090602756,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_77435c2090602756"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77435c2090602756)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77435c2090602756)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77435c2090602756)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77435c2090602756)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77435c2090602756)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77435c2090602756)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77435c2090602756)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77435c2090602756)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77435c2090602756)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77435c2090602756)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77435c2090602756)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77435c2090602756)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77435c2090602756)]
    fn reference_77435c2090602756(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77435c2090602756"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae5a20f0abdaf766(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE5A20F0ABDAF766,
        GROUP_NAME,
        "count_pcre_checks_tests_ae5a20f0abdaf766"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae5a20f0abdaf766)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae5a20f0abdaf766)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae5a20f0abdaf766)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae5a20f0abdaf766)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae5a20f0abdaf766)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae5a20f0abdaf766)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae5a20f0abdaf766)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae5a20f0abdaf766)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae5a20f0abdaf766)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae5a20f0abdaf766)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae5a20f0abdaf766)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae5a20f0abdaf766)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae5a20f0abdaf766)]
    fn native_ae5a20f0abdaf766(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae5a20f0abdaf766"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae5a20f0abdaf766(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE5A20F0ABDAF766,
        GROUP_NAME,
        "count_rust_checks_tests_ae5a20f0abdaf766"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae5a20f0abdaf766)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae5a20f0abdaf766)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae5a20f0abdaf766)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae5a20f0abdaf766)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae5a20f0abdaf766)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae5a20f0abdaf766)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae5a20f0abdaf766)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae5a20f0abdaf766)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae5a20f0abdaf766)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae5a20f0abdaf766)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae5a20f0abdaf766)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae5a20f0abdaf766)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae5a20f0abdaf766)]
    fn rust_ae5a20f0abdaf766(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae5a20f0abdaf766"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae5a20f0abdaf766(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE5A20F0ABDAF766,
        GROUP_NAME,
        "count_rust_checks_tests_ae5a20f0abdaf766"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae5a20f0abdaf766)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae5a20f0abdaf766)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae5a20f0abdaf766)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae5a20f0abdaf766)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae5a20f0abdaf766)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae5a20f0abdaf766)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae5a20f0abdaf766)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae5a20f0abdaf766)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae5a20f0abdaf766)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae5a20f0abdaf766)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae5a20f0abdaf766)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae5a20f0abdaf766)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae5a20f0abdaf766)]
    fn reference_ae5a20f0abdaf766(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae5a20f0abdaf766"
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
                criterion::BenchmarkId::new(NATIVE_14FD5BC1C6C8235F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_14fd5bc1c6c8235f(regime);
                    bencher.iter(|| native_14fd5bc1c6c8235f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14FD5BC1C6C8235F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14fd5bc1c6c8235f(regime);
                    bencher.iter(|| rust_14fd5bc1c6c8235f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14FD5BC1C6C8235F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14fd5bc1c6c8235f(regime);
                    bencher.iter(|| reference_14fd5bc1c6c8235f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9608B14A8BDCED52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9608b14a8bdced52(regime);
                    bencher.iter(|| native_9608b14a8bdced52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9608B14A8BDCED52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9608b14a8bdced52(regime);
                    bencher.iter(|| rust_9608b14a8bdced52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9608B14A8BDCED52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9608b14a8bdced52(regime);
                    bencher.iter(|| reference_9608b14a8bdced52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF59EA885307E2F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df59ea885307e2f9(regime);
                    bencher.iter(|| native_df59ea885307e2f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF59EA885307E2F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df59ea885307e2f9(regime);
                    bencher.iter(|| rust_df59ea885307e2f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF59EA885307E2F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df59ea885307e2f9(regime);
                    bencher.iter(|| reference_df59ea885307e2f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECEC293CF7E7A83C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ecec293cf7e7a83c(regime);
                    bencher.iter(|| native_ecec293cf7e7a83c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECEC293CF7E7A83C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecec293cf7e7a83c(regime);
                    bencher.iter(|| rust_ecec293cf7e7a83c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECEC293CF7E7A83C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecec293cf7e7a83c(regime);
                    bencher.iter(|| reference_ecec293cf7e7a83c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_119B4C7B1585706C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_119b4c7b1585706c(regime);
                    bencher.iter(|| native_119b4c7b1585706c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_119B4C7B1585706C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_119b4c7b1585706c(regime);
                    bencher.iter(|| rust_119b4c7b1585706c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_119B4C7B1585706C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_119b4c7b1585706c(regime);
                    bencher.iter(|| reference_119b4c7b1585706c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88D6AE8141453A1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88d6ae8141453a1f(regime);
                    bencher.iter(|| native_88d6ae8141453a1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88D6AE8141453A1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88d6ae8141453a1f(regime);
                    bencher.iter(|| rust_88d6ae8141453a1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88D6AE8141453A1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88d6ae8141453a1f(regime);
                    bencher.iter(|| reference_88d6ae8141453a1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93607394E468073F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93607394e468073f(regime);
                    bencher.iter(|| native_93607394e468073f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93607394E468073F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93607394e468073f(regime);
                    bencher.iter(|| rust_93607394e468073f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93607394E468073F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93607394e468073f(regime);
                    bencher.iter(|| reference_93607394e468073f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F027E47F0826D0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f027e47f0826d0c(regime);
                    bencher.iter(|| native_3f027e47f0826d0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F027E47F0826D0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f027e47f0826d0c(regime);
                    bencher.iter(|| rust_3f027e47f0826d0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F027E47F0826D0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f027e47f0826d0c(regime);
                    bencher.iter(|| reference_3f027e47f0826d0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_252BECC1AF907FDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_252becc1af907fdb(regime);
                    bencher.iter(|| native_252becc1af907fdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_252BECC1AF907FDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_252becc1af907fdb(regime);
                    bencher.iter(|| rust_252becc1af907fdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_252BECC1AF907FDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_252becc1af907fdb(regime);
                    bencher.iter(|| reference_252becc1af907fdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C25291493AA10B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c25291493aa10b9(regime);
                    bencher.iter(|| rust_3c25291493aa10b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C25291493AA10B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c25291493aa10b9(regime);
                    bencher.iter(|| reference_3c25291493aa10b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_207C5904B9E9F981.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_207c5904b9e9f981(regime);
                    bencher.iter(|| native_207c5904b9e9f981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_207C5904B9E9F981.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_207c5904b9e9f981(regime);
                    bencher.iter(|| rust_207c5904b9e9f981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_207C5904B9E9F981.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_207c5904b9e9f981(regime);
                    bencher.iter(|| reference_207c5904b9e9f981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3954863F1AADB927.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3954863f1aadb927(regime);
                    bencher.iter(|| native_3954863f1aadb927(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3954863F1AADB927.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3954863f1aadb927(regime);
                    bencher.iter(|| rust_3954863f1aadb927(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3954863F1AADB927.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3954863f1aadb927(regime);
                    bencher.iter(|| reference_3954863f1aadb927(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54B80F2C56EF4BC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54b80f2c56ef4bc8(regime);
                    bencher.iter(|| native_54b80f2c56ef4bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54B80F2C56EF4BC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54b80f2c56ef4bc8(regime);
                    bencher.iter(|| rust_54b80f2c56ef4bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54B80F2C56EF4BC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54b80f2c56ef4bc8(regime);
                    bencher.iter(|| reference_54b80f2c56ef4bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_120C0715C99C769A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_120c0715c99c769a(regime);
                    bencher.iter(|| native_120c0715c99c769a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_120C0715C99C769A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_120c0715c99c769a(regime);
                    bencher.iter(|| rust_120c0715c99c769a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_120C0715C99C769A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_120c0715c99c769a(regime);
                    bencher.iter(|| reference_120c0715c99c769a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF988E220F147249.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff988e220f147249(regime);
                    bencher.iter(|| native_ff988e220f147249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF988E220F147249.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff988e220f147249(regime);
                    bencher.iter(|| rust_ff988e220f147249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF988E220F147249.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff988e220f147249(regime);
                    bencher.iter(|| reference_ff988e220f147249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5A0842E2E5EE2D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5a0842e2e5ee2d9(regime);
                    bencher.iter(|| native_e5a0842e2e5ee2d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5A0842E2E5EE2D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5a0842e2e5ee2d9(regime);
                    bencher.iter(|| rust_e5a0842e2e5ee2d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5A0842E2E5EE2D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5a0842e2e5ee2d9(regime);
                    bencher.iter(|| reference_e5a0842e2e5ee2d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7604AC691A734C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7604ac691a734c8(regime);
                    bencher.iter(|| native_f7604ac691a734c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7604AC691A734C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7604ac691a734c8(regime);
                    bencher.iter(|| rust_f7604ac691a734c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7604AC691A734C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7604ac691a734c8(regime);
                    bencher.iter(|| reference_f7604ac691a734c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2616C6A5FA42E3F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2616c6a5fa42e3f2(regime);
                    bencher.iter(|| native_2616c6a5fa42e3f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2616C6A5FA42E3F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2616c6a5fa42e3f2(regime);
                    bencher.iter(|| rust_2616c6a5fa42e3f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2616C6A5FA42E3F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2616c6a5fa42e3f2(regime);
                    bencher.iter(|| reference_2616c6a5fa42e3f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB7C14083F91D860.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb7c14083f91d860(regime);
                    bencher.iter(|| native_fb7c14083f91d860(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB7C14083F91D860.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb7c14083f91d860(regime);
                    bencher.iter(|| rust_fb7c14083f91d860(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB7C14083F91D860.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb7c14083f91d860(regime);
                    bencher.iter(|| reference_fb7c14083f91d860(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CAF8FA354B3334A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0caf8fa354b3334a(regime);
                    bencher.iter(|| native_0caf8fa354b3334a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CAF8FA354B3334A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0caf8fa354b3334a(regime);
                    bencher.iter(|| rust_0caf8fa354b3334a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CAF8FA354B3334A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0caf8fa354b3334a(regime);
                    bencher.iter(|| reference_0caf8fa354b3334a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE35A733AD4F389C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce35a733ad4f389c(regime);
                    bencher.iter(|| native_ce35a733ad4f389c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE35A733AD4F389C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce35a733ad4f389c(regime);
                    bencher.iter(|| rust_ce35a733ad4f389c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE35A733AD4F389C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce35a733ad4f389c(regime);
                    bencher.iter(|| reference_ce35a733ad4f389c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_731E38D125C11154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_731e38d125c11154(regime);
                    bencher.iter(|| native_731e38d125c11154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_731E38D125C11154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_731e38d125c11154(regime);
                    bencher.iter(|| rust_731e38d125c11154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_731E38D125C11154.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_731e38d125c11154(regime);
                    bencher.iter(|| reference_731e38d125c11154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAF720AE558B14FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eaf720ae558b14fe(regime);
                    bencher.iter(|| native_eaf720ae558b14fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAF720AE558B14FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eaf720ae558b14fe(regime);
                    bencher.iter(|| rust_eaf720ae558b14fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAF720AE558B14FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eaf720ae558b14fe(regime);
                    bencher.iter(|| reference_eaf720ae558b14fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C11743EE758A6F2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c11743ee758a6f2e(regime);
                    bencher.iter(|| native_c11743ee758a6f2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C11743EE758A6F2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c11743ee758a6f2e(regime);
                    bencher.iter(|| rust_c11743ee758a6f2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C11743EE758A6F2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c11743ee758a6f2e(regime);
                    bencher.iter(|| reference_c11743ee758a6f2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FB2511B1BA1169A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fb2511b1ba1169a(regime);
                    bencher.iter(|| native_4fb2511b1ba1169a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FB2511B1BA1169A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fb2511b1ba1169a(regime);
                    bencher.iter(|| rust_4fb2511b1ba1169a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FB2511B1BA1169A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fb2511b1ba1169a(regime);
                    bencher.iter(|| reference_4fb2511b1ba1169a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A0FFC7C7903C0F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a0ffc7c7903c0f1(regime);
                    bencher.iter(|| native_3a0ffc7c7903c0f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A0FFC7C7903C0F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a0ffc7c7903c0f1(regime);
                    bencher.iter(|| rust_3a0ffc7c7903c0f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A0FFC7C7903C0F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a0ffc7c7903c0f1(regime);
                    bencher.iter(|| reference_3a0ffc7c7903c0f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB241296254C8855.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab241296254c8855(regime);
                    bencher.iter(|| native_ab241296254c8855(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB241296254C8855.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab241296254c8855(regime);
                    bencher.iter(|| rust_ab241296254c8855(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB241296254C8855.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab241296254c8855(regime);
                    bencher.iter(|| reference_ab241296254c8855(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A33FFFFFC069BB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a33fffffc069bb2(regime);
                    bencher.iter(|| native_2a33fffffc069bb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A33FFFFFC069BB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a33fffffc069bb2(regime);
                    bencher.iter(|| rust_2a33fffffc069bb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A33FFFFFC069BB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a33fffffc069bb2(regime);
                    bencher.iter(|| reference_2a33fffffc069bb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB1D3A66AC1AB794.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db1d3a66ac1ab794(regime);
                    bencher.iter(|| native_db1d3a66ac1ab794(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB1D3A66AC1AB794.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db1d3a66ac1ab794(regime);
                    bencher.iter(|| rust_db1d3a66ac1ab794(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB1D3A66AC1AB794.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db1d3a66ac1ab794(regime);
                    bencher.iter(|| reference_db1d3a66ac1ab794(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2ADA1EABD896A6FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ada1eabd896a6fa(regime);
                    bencher.iter(|| native_2ada1eabd896a6fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2ADA1EABD896A6FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ada1eabd896a6fa(regime);
                    bencher.iter(|| rust_2ada1eabd896a6fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2ADA1EABD896A6FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ada1eabd896a6fa(regime);
                    bencher.iter(|| reference_2ada1eabd896a6fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77435C2090602756.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77435c2090602756(regime);
                    bencher.iter(|| native_77435c2090602756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77435C2090602756.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77435c2090602756(regime);
                    bencher.iter(|| rust_77435c2090602756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77435C2090602756.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77435c2090602756(regime);
                    bencher.iter(|| reference_77435c2090602756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE5A20F0ABDAF766.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae5a20f0abdaf766(regime);
                    bencher.iter(|| native_ae5a20f0abdaf766(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE5A20F0ABDAF766.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae5a20f0abdaf766(regime);
                    bencher.iter(|| rust_ae5a20f0abdaf766(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE5A20F0ABDAF766.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae5a20f0abdaf766(regime);
                    bencher.iter(|| reference_ae5a20f0abdaf766(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_14FD5BC1C6C8235F , RUST_14FD5BC1C6C8235F , REFERENCE_14FD5BC1C6C8235F , NATIVE_9608B14A8BDCED52 , RUST_9608B14A8BDCED52 , REFERENCE_9608B14A8BDCED52 , NATIVE_DF59EA885307E2F9 , RUST_DF59EA885307E2F9 , REFERENCE_DF59EA885307E2F9 , NATIVE_ECEC293CF7E7A83C , RUST_ECEC293CF7E7A83C , REFERENCE_ECEC293CF7E7A83C , NATIVE_119B4C7B1585706C , RUST_119B4C7B1585706C , REFERENCE_119B4C7B1585706C , NATIVE_88D6AE8141453A1F , RUST_88D6AE8141453A1F , REFERENCE_88D6AE8141453A1F , NATIVE_93607394E468073F , RUST_93607394E468073F , REFERENCE_93607394E468073F , NATIVE_3F027E47F0826D0C , RUST_3F027E47F0826D0C , REFERENCE_3F027E47F0826D0C , NATIVE_252BECC1AF907FDB , RUST_252BECC1AF907FDB , REFERENCE_252BECC1AF907FDB , RUST_3C25291493AA10B9 , REFERENCE_3C25291493AA10B9 , NATIVE_207C5904B9E9F981 , RUST_207C5904B9E9F981 , REFERENCE_207C5904B9E9F981 , NATIVE_3954863F1AADB927 , RUST_3954863F1AADB927 , REFERENCE_3954863F1AADB927 , NATIVE_54B80F2C56EF4BC8 , RUST_54B80F2C56EF4BC8 , REFERENCE_54B80F2C56EF4BC8 , NATIVE_120C0715C99C769A , RUST_120C0715C99C769A , REFERENCE_120C0715C99C769A , NATIVE_FF988E220F147249 , RUST_FF988E220F147249 , REFERENCE_FF988E220F147249 , NATIVE_E5A0842E2E5EE2D9 , RUST_E5A0842E2E5EE2D9 , REFERENCE_E5A0842E2E5EE2D9 , NATIVE_F7604AC691A734C8 , RUST_F7604AC691A734C8 , REFERENCE_F7604AC691A734C8 , NATIVE_2616C6A5FA42E3F2 , RUST_2616C6A5FA42E3F2 , REFERENCE_2616C6A5FA42E3F2 , NATIVE_FB7C14083F91D860 , RUST_FB7C14083F91D860 , REFERENCE_FB7C14083F91D860 , NATIVE_0CAF8FA354B3334A , RUST_0CAF8FA354B3334A , REFERENCE_0CAF8FA354B3334A , NATIVE_CE35A733AD4F389C , RUST_CE35A733AD4F389C , REFERENCE_CE35A733AD4F389C , NATIVE_731E38D125C11154 , RUST_731E38D125C11154 , REFERENCE_731E38D125C11154 , NATIVE_EAF720AE558B14FE , RUST_EAF720AE558B14FE , REFERENCE_EAF720AE558B14FE , NATIVE_C11743EE758A6F2E , RUST_C11743EE758A6F2E , REFERENCE_C11743EE758A6F2E , NATIVE_4FB2511B1BA1169A , RUST_4FB2511B1BA1169A , REFERENCE_4FB2511B1BA1169A , NATIVE_3A0FFC7C7903C0F1 , RUST_3A0FFC7C7903C0F1 , REFERENCE_3A0FFC7C7903C0F1 , NATIVE_AB241296254C8855 , RUST_AB241296254C8855 , REFERENCE_AB241296254C8855 , NATIVE_2A33FFFFFC069BB2 , RUST_2A33FFFFFC069BB2 , REFERENCE_2A33FFFFFC069BB2 , NATIVE_DB1D3A66AC1AB794 , RUST_DB1D3A66AC1AB794 , REFERENCE_DB1D3A66AC1AB794 , NATIVE_2ADA1EABD896A6FA , RUST_2ADA1EABD896A6FA , REFERENCE_2ADA1EABD896A6FA , NATIVE_77435C2090602756 , RUST_77435C2090602756 , REFERENCE_77435C2090602756 , NATIVE_AE5A20F0ABDAF766 , RUST_AE5A20F0ABDAF766 , REFERENCE_AE5A20F0ABDAF766] , } , } ,);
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
