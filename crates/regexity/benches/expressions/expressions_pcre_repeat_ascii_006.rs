//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_006";
regexity::regex!(Native0, "2201[0-9A-F]{8}\\.dat", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "2201[0-9A-F]{8}\\.dat", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "IjbeAAAAAugAgAA[A-Za-z0-9+\\/]{26}SMfGAJAAALoHAAAA",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "IjbeAAAAAugAgAA[A-Za-z0-9+\\/]{26}SMfGAJAAALoHAAAA",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "alias UrlFilter[0-9]{2,5} eval;\"", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "alias UrlFilter[0-9]{2,5} eval;\"", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "mshta\\.exe http:\\/\\/[a-z0-9\\.\\/]{5,30}\\.hta",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "mshta\\.exe http:\\/\\/[a-z0-9\\.\\/]{5,30}\\.hta",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\.[a-z0-9]{6}\\.js", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\.[a-z0-9]{6}\\.js", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "-e[0-9]{13}\\.", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "-e[0-9]{13}\\.", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "-e[0-9]{13}-", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "-e[0-9]{13}-", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "SI23gAAAALoAIAAA[A-Za-z0-9+\\/]{26}jHxgCQAAC6BwAAA",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "SI23gAAAALoAIAAA[A-Za-z0-9+\\/]{26}jHxgCQAAC6BwAAA",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "port=[0-9]{1,5}SPLIT", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "port=[0-9]{1,5}SPLIT", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "/[a-fA-F0-9]{6,40}/", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "/[a-fA-F0-9]{6,40}/", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "iNt4AAAAC6ACAAA[A-Za-z0-9+\\/]{26}Ix8YAkAAAugcAAA",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "iNt4AAAAC6ACAAA[A-Za-z0-9+\\/]{26}Ix8YAkAAAugcAAA",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "2101[0-9A-F]{8}\\.dat", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "2101[0-9A-F]{8}\\.dat", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "1201[0-9A-F]{8}\\.dat", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "1201[0-9A-F]{8}\\.dat", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\$[a-z]{4} = str_replace\\(\"[a-z][a-z]?\",\"\",\"",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\$[a-z]{4} = str_replace\\(\"[a-z][a-z]?\",\"\",\"",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\$[a-z]{4}=\"[a-zA-Z0-9]{70}", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\$[a-z]{4}=\"[a-zA-Z0-9]{70}", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\|[0-9a-z]{2,5}\\|\\|[0-9a-z]{2,5}\\|\\|[0-9a-z]{2,5}\\|\\|[0-9a-z]{2,5}\\|",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\|[0-9a-z]{2,5}\\|\\|[0-9a-z]{2,5}\\|\\|[0-9a-z]{2,5}\\|\\|[0-9a-z]{2,5}\\|",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\$[a-z]{4}\\.\\$[a-z]{4}\\.\\$[a-z]{4}\\.\\$[a-z]{4}\\)\\)\\); \\$[a-z]{4}\\(\\);",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\$[a-z]{4}\\.\\$[a-z]{4}\\.\\$[a-z]{4}\\.\\$[a-z]{4}\\)\\)\\); \\$[a-z]{4}\\(\\);",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "undisclosed-recipients:[;,]*", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "undisclosed-recipients:[;,]*", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\/[A-Za-z]*\\?hl=en", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\/[A-Za-z]*\\?hl=en", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\[VARIABLE[0-9]*\\]", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\[VARIABLE[0-9]*\\]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\([ \\t]*void[ \\t]*\\)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\([ \\t]*void[ \\t]*\\)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "VBoxTrayToolWnd(Class)?", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "VBoxTrayToolWnd(Class)?", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "out of( the)? office", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "out of( the)? office", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\[confluence\\.plugins\\.synchrony\\.SynchronyContextProvider\\] getContextMap (\\n )?-- url: \\/pages\\/createpage-entervariables\\.action",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\[confluence\\.plugins\\.synchrony\\.SynchronyContextProvider\\] getContextMap (\\n )?-- url: \\/pages\\/createpage-entervariables\\.action",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "zeitwerk/(core_ext/)?kernel\\.rb", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "zeitwerk/(core_ext/)?kernel\\.rb", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "; Thor (E)? Build/", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "; Thor (E)? Build/", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "fetchall\\(PDO::FETCH_FUNC[\\n\\t ]{0,500}[,}\\)]",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "fetchall\\(PDO::FETCH_FUNC[\\n\\t ]{0,500}[,}\\)]",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "open\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]>>",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "open\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]>>",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]realm=\\$",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]realm=\\$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]password=\\$",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]password=\\$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]username=\\$",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]username=\\$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\([0-9]?[0-9]:[0-9][0-9]:[0-9][0-9] [AP]M\\)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\([0-9]?[0-9]:[0-9][0-9]:[0-9][0-9] [AP]M\\)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3699usize,
        id: "3297291f6ab1b971",
        pattern: "2201[0-9A-F]{8}\\.dat",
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
        index: 4912usize,
        id: "341e6ead3ef6f2a2",
        pattern: "IjbeAAAAAugAgAA[A-Za-z0-9+\\/]{26}SMfGAJAAALoHAAAA",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_cisco_asa_lineviper_rayinitiator_sep25.yar",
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
        index: 13056usize,
        id: "596e4bcfd2bbc900",
        pattern: "alias UrlFilter[0-9]{2,5} eval;\"",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_nk_inkysquid.yar",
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
        index: 13565usize,
        id: "5ce3220bd1bea7e2",
        pattern: "mshta\\.exe http:\\/\\/[a-z0-9\\.\\/]{5,30}\\.hta",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_babyshark.yar",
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
        index: 6683usize,
        id: "5e68fb513d1bb8ea",
        pattern: "\\.[a-z0-9]{6}\\.js",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/crime_socgholish.yar",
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
        index: 3393usize,
        id: "7a4a82228e7c7927",
        pattern: "-e[0-9]{13}\\.",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/image-edit.php",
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
        index: 3392usize,
        id: "7d2a3137fccc3870",
        pattern: "-e[0-9]{13}-",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/image-edit.php",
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
        index: 5133usize,
        id: "93f210b8ec9379d5",
        pattern: "SI23gAAAALoAIAAA[A-Za-z0-9+\\/]{26}jHxgCQAAC6BwAAA",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_cisco_asa_lineviper_rayinitiator_sep25.yar",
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
        index: 13652usize,
        id: "a1633b9ed0adf9bd",
        pattern: "port=[0-9]{1,5}SPLIT",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_jRAT.yar",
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
        index: 3598usize,
        id: "c7af6f4cb25eea19",
        pattern: "/[a-fA-F0-9]{6,40}/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 13441usize,
        id: "d366fec71f1be397",
        pattern: "iNt4AAAAC6ACAAA[A-Za-z0-9+\\/]{26}Ix8YAkAAAugcAAA",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_cisco_asa_lineviper_rayinitiator_sep25.yar",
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
        index: 3698usize,
        id: "e36ab7b2d22a58c0",
        pattern: "2101[0-9A-F]{8}\\.dat",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 3694usize,
        id: "f190fe1c7c20e3ae",
        pattern: "1201[0-9A-F]{8}\\.dat",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 6287usize,
        id: "5eb84cd33fe21319",
        pattern: "\\$[a-z]{4} = str_replace\\(\"[a-z][a-z]?\",\"\",\"",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/webshells/WShell_THOR_Webshells.yar",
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
        index: 6288usize,
        id: "f57f1bd99a983bdf",
        pattern: "\\$[a-z]{4}=\"[a-zA-Z0-9]{70}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/webshells/WShell_THOR_Webshells.yar",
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
        index: 8553usize,
        id: "8dac56d7644919b1",
        pattern: "\\|[0-9a-z]{2,5}\\|\\|[0-9a-z]{2,5}\\|\\|[0-9a-z]{2,5}\\|\\|[0-9a-z]{2,5}\\|",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RANSOM_Comodosec.yar",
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
        index: 6289usize,
        id: "f5251f9187041b5d",
        pattern: "\\$[a-z]{4}\\.\\$[a-z]{4}\\.\\$[a-z]{4}\\.\\$[a-z]{4}\\)\\)\\); \\$[a-z]{4}\\(\\);",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/webshells/WShell_THOR_Webshells.yar",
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
        index: 13838usize,
        id: "3d8fea19af812d12",
        pattern: "undisclosed-recipients:[;,]*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 6844usize,
        id: "60f91d7869bdfaa1",
        pattern: "\\/[A-Za-z]*\\?hl=en",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_Mirage.yar",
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
        index: 7399usize,
        id: "9f240e954148b4e5",
        pattern: "\\[VARIABLE[0-9]*\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Bookmarks/Bookmark.php",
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
        index: 6519usize,
        id: "0bf39ab9c71db784",
        pattern: "\\([ \\t]*void[ \\t]*\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/Lexer/TokenEmulator/VoidCastEmulator.php",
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
        index: 5224usize,
        id: "39cc530cd5ea9ebb",
        pattern: "VBoxTrayToolWnd(Class)?",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 13618usize,
        id: "3b530bbd59691f95",
        pattern: "out of( the)? office",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/email_in.pl",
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
        index: 7436usize,
        id: "6730511b39b1cbe8",
        pattern: "\\[confluence\\.plugins\\.synchrony\\.SynchronyContextProvider\\] getContextMap (\\n )?-- url: \\/pages\\/createpage-entervariables\\.action",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_cve_2021_26084_confluence_log.yar",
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
        index: 13933usize,
        id: "967f4b1d09d69c7c",
        pattern: "zeitwerk/(core_ext/)?kernel\\.rb",
        engine: "Ruby Onigmo",
        url: "https://github.com/sinatra/sinatra/blob/cb22afd7902b566b6eaba6c4ea89739494a65d12/lib/sinatra/base.rb",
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
        index: 3776usize,
        id: "f4708be58c466c17",
        pattern: "; Thor (E)? Build/",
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
        index: 13271usize,
        id: "2dbdd328092d7573",
        pattern: "fetchall\\(PDO::FETCH_FUNC[\\n\\t ]{0,500}[,}\\)]",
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
        index: 13608usize,
        id: "2ab1492714982c76",
        pattern: "open\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]>>",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 13795usize,
        id: "61332e250c84c420",
        pattern: "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]realm=\\$",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 13794usize,
        id: "66c527d86dda748e",
        pattern: "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]password=\\$",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 13796usize,
        id: "f2fdb50955e53559",
        pattern: "syswrite\\(\\*fd,[\\x09\\x20]{0,32}[\\x22\\x27]username=\\$",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 6520usize,
        id: "a8b38c07efd22f59",
        pattern: "\\([0-9]?[0-9]:[0-9][0-9]:[0-9][0-9] [AP]M\\)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
    fn setup_rust_3297291f6ab1b971(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3297291F6AB1B971,
        GROUP_NAME,
        "count_rust_2201_0_9a_f_3297291f6ab1b971"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3297291f6ab1b971)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3297291f6ab1b971)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3297291f6ab1b971)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3297291f6ab1b971)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3297291f6ab1b971)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3297291f6ab1b971)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3297291f6ab1b971)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3297291f6ab1b971)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3297291f6ab1b971)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3297291f6ab1b971)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3297291f6ab1b971)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3297291f6ab1b971)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3297291f6ab1b971)]
    fn rust_3297291f6ab1b971(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3297291f6ab1b971"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3297291f6ab1b971(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3297291F6AB1B971,
        GROUP_NAME,
        "count_rust_2201_0_9a_f_3297291f6ab1b971"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3297291f6ab1b971)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3297291f6ab1b971)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3297291f6ab1b971)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3297291f6ab1b971)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3297291f6ab1b971)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3297291f6ab1b971)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3297291f6ab1b971)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3297291f6ab1b971)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3297291f6ab1b971)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3297291f6ab1b971)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3297291f6ab1b971)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3297291f6ab1b971)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3297291f6ab1b971)]
    fn reference_3297291f6ab1b971(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3297291f6ab1b971"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_341e6ead3ef6f2a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_341E6EAD3EF6F2A2,
        GROUP_NAME,
        "count_rust_ijbeaaaaaugagaa_a_za_z0_341e6ead3ef6f2a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_341e6ead3ef6f2a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_341e6ead3ef6f2a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_341e6ead3ef6f2a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_341e6ead3ef6f2a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_341e6ead3ef6f2a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_341e6ead3ef6f2a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_341e6ead3ef6f2a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_341e6ead3ef6f2a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_341e6ead3ef6f2a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_341e6ead3ef6f2a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_341e6ead3ef6f2a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_341e6ead3ef6f2a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_341e6ead3ef6f2a2)]
    fn rust_341e6ead3ef6f2a2(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_341e6ead3ef6f2a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_341e6ead3ef6f2a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_341E6EAD3EF6F2A2,
        GROUP_NAME,
        "count_rust_ijbeaaaaaugagaa_a_za_z0_341e6ead3ef6f2a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_341e6ead3ef6f2a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_341e6ead3ef6f2a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_341e6ead3ef6f2a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_341e6ead3ef6f2a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_341e6ead3ef6f2a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_341e6ead3ef6f2a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_341e6ead3ef6f2a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_341e6ead3ef6f2a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_341e6ead3ef6f2a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_341e6ead3ef6f2a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_341e6ead3ef6f2a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_341e6ead3ef6f2a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_341e6ead3ef6f2a2)]
    fn reference_341e6ead3ef6f2a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_341e6ead3ef6f2a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_596e4bcfd2bbc900(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_596E4BCFD2BBC900,
        GROUP_NAME,
        "count_rust_alias_urlfilter_0_9_596e4bcfd2bbc900"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_596e4bcfd2bbc900)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_596e4bcfd2bbc900)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_596e4bcfd2bbc900)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_596e4bcfd2bbc900)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_596e4bcfd2bbc900)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_596e4bcfd2bbc900)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_596e4bcfd2bbc900)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_596e4bcfd2bbc900)]
    #[bench::space_run(args = (8usize), setup = setup_rust_596e4bcfd2bbc900)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_596e4bcfd2bbc900)]
    #[bench::alternating(args = (10usize), setup = setup_rust_596e4bcfd2bbc900)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_596e4bcfd2bbc900)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_596e4bcfd2bbc900)]
    fn rust_596e4bcfd2bbc900(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_596e4bcfd2bbc900"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_596e4bcfd2bbc900(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_596E4BCFD2BBC900,
        GROUP_NAME,
        "count_rust_alias_urlfilter_0_9_596e4bcfd2bbc900"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_596e4bcfd2bbc900)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_596e4bcfd2bbc900)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_596e4bcfd2bbc900)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_596e4bcfd2bbc900)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_596e4bcfd2bbc900)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_596e4bcfd2bbc900)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_596e4bcfd2bbc900)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_596e4bcfd2bbc900)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_596e4bcfd2bbc900)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_596e4bcfd2bbc900)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_596e4bcfd2bbc900)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_596e4bcfd2bbc900)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_596e4bcfd2bbc900)]
    fn reference_596e4bcfd2bbc900(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_596e4bcfd2bbc900"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ce3220bd1bea7e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CE3220BD1BEA7E2,
        GROUP_NAME,
        "count_rust_mshta_exe_http_a_5ce3220bd1bea7e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ce3220bd1bea7e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ce3220bd1bea7e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ce3220bd1bea7e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ce3220bd1bea7e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ce3220bd1bea7e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ce3220bd1bea7e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ce3220bd1bea7e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ce3220bd1bea7e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ce3220bd1bea7e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ce3220bd1bea7e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ce3220bd1bea7e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ce3220bd1bea7e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ce3220bd1bea7e2)]
    fn rust_5ce3220bd1bea7e2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ce3220bd1bea7e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ce3220bd1bea7e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CE3220BD1BEA7E2,
        GROUP_NAME,
        "count_rust_mshta_exe_http_a_5ce3220bd1bea7e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ce3220bd1bea7e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ce3220bd1bea7e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ce3220bd1bea7e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ce3220bd1bea7e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ce3220bd1bea7e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ce3220bd1bea7e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ce3220bd1bea7e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ce3220bd1bea7e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ce3220bd1bea7e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ce3220bd1bea7e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ce3220bd1bea7e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ce3220bd1bea7e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ce3220bd1bea7e2)]
    fn reference_5ce3220bd1bea7e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ce3220bd1bea7e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e68fb513d1bb8ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E68FB513D1BB8EA,
        GROUP_NAME,
        "count_rust_a_z0_9_6_5e68fb513d1bb8ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e68fb513d1bb8ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e68fb513d1bb8ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e68fb513d1bb8ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e68fb513d1bb8ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e68fb513d1bb8ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e68fb513d1bb8ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e68fb513d1bb8ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e68fb513d1bb8ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e68fb513d1bb8ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e68fb513d1bb8ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e68fb513d1bb8ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e68fb513d1bb8ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e68fb513d1bb8ea)]
    fn rust_5e68fb513d1bb8ea(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e68fb513d1bb8ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e68fb513d1bb8ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E68FB513D1BB8EA,
        GROUP_NAME,
        "count_rust_a_z0_9_6_5e68fb513d1bb8ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e68fb513d1bb8ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e68fb513d1bb8ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e68fb513d1bb8ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e68fb513d1bb8ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e68fb513d1bb8ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e68fb513d1bb8ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e68fb513d1bb8ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e68fb513d1bb8ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e68fb513d1bb8ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e68fb513d1bb8ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e68fb513d1bb8ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e68fb513d1bb8ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e68fb513d1bb8ea)]
    fn reference_5e68fb513d1bb8ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e68fb513d1bb8ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a4a82228e7c7927(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A4A82228E7C7927,
        GROUP_NAME,
        "count_rust_e_0_9_13_7a4a82228e7c7927"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a4a82228e7c7927)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a4a82228e7c7927)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a4a82228e7c7927)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a4a82228e7c7927)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a4a82228e7c7927)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a4a82228e7c7927)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a4a82228e7c7927)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a4a82228e7c7927)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a4a82228e7c7927)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a4a82228e7c7927)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a4a82228e7c7927)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a4a82228e7c7927)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a4a82228e7c7927)]
    fn rust_7a4a82228e7c7927(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a4a82228e7c7927"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a4a82228e7c7927(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A4A82228E7C7927,
        GROUP_NAME,
        "count_rust_e_0_9_13_7a4a82228e7c7927"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a4a82228e7c7927)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a4a82228e7c7927)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a4a82228e7c7927)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a4a82228e7c7927)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a4a82228e7c7927)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a4a82228e7c7927)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a4a82228e7c7927)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a4a82228e7c7927)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a4a82228e7c7927)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a4a82228e7c7927)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a4a82228e7c7927)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a4a82228e7c7927)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a4a82228e7c7927)]
    fn reference_7a4a82228e7c7927(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a4a82228e7c7927"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d2a3137fccc3870(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D2A3137FCCC3870,
        GROUP_NAME,
        "count_rust_e_0_9_13_7d2a3137fccc3870"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d2a3137fccc3870)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d2a3137fccc3870)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d2a3137fccc3870)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d2a3137fccc3870)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d2a3137fccc3870)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d2a3137fccc3870)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d2a3137fccc3870)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d2a3137fccc3870)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d2a3137fccc3870)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d2a3137fccc3870)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d2a3137fccc3870)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d2a3137fccc3870)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d2a3137fccc3870)]
    fn rust_7d2a3137fccc3870(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d2a3137fccc3870"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d2a3137fccc3870(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D2A3137FCCC3870,
        GROUP_NAME,
        "count_rust_e_0_9_13_7d2a3137fccc3870"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d2a3137fccc3870)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d2a3137fccc3870)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d2a3137fccc3870)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d2a3137fccc3870)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d2a3137fccc3870)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d2a3137fccc3870)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d2a3137fccc3870)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d2a3137fccc3870)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d2a3137fccc3870)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d2a3137fccc3870)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d2a3137fccc3870)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d2a3137fccc3870)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d2a3137fccc3870)]
    fn reference_7d2a3137fccc3870(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d2a3137fccc3870"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93f210b8ec9379d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93F210B8EC9379D5,
        GROUP_NAME,
        "count_rust_si23gaaaaloaiaaa_a_za_z0_93f210b8ec9379d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93f210b8ec9379d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93f210b8ec9379d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93f210b8ec9379d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93f210b8ec9379d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93f210b8ec9379d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93f210b8ec9379d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93f210b8ec9379d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93f210b8ec9379d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93f210b8ec9379d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93f210b8ec9379d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93f210b8ec9379d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93f210b8ec9379d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93f210b8ec9379d5)]
    fn rust_93f210b8ec9379d5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93f210b8ec9379d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93f210b8ec9379d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93F210B8EC9379D5,
        GROUP_NAME,
        "count_rust_si23gaaaaloaiaaa_a_za_z0_93f210b8ec9379d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93f210b8ec9379d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93f210b8ec9379d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93f210b8ec9379d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93f210b8ec9379d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93f210b8ec9379d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93f210b8ec9379d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93f210b8ec9379d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93f210b8ec9379d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93f210b8ec9379d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93f210b8ec9379d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93f210b8ec9379d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93f210b8ec9379d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93f210b8ec9379d5)]
    fn reference_93f210b8ec9379d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93f210b8ec9379d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1633b9ed0adf9bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1633B9ED0ADF9BD,
        GROUP_NAME,
        "count_rust_port_0_9_1_a1633b9ed0adf9bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1633b9ed0adf9bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1633b9ed0adf9bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1633b9ed0adf9bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1633b9ed0adf9bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1633b9ed0adf9bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1633b9ed0adf9bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1633b9ed0adf9bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1633b9ed0adf9bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1633b9ed0adf9bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1633b9ed0adf9bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1633b9ed0adf9bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1633b9ed0adf9bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1633b9ed0adf9bd)]
    fn rust_a1633b9ed0adf9bd(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1633b9ed0adf9bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1633b9ed0adf9bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1633B9ED0ADF9BD,
        GROUP_NAME,
        "count_rust_port_0_9_1_a1633b9ed0adf9bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1633b9ed0adf9bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1633b9ed0adf9bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1633b9ed0adf9bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1633b9ed0adf9bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1633b9ed0adf9bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1633b9ed0adf9bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1633b9ed0adf9bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1633b9ed0adf9bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1633b9ed0adf9bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1633b9ed0adf9bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1633b9ed0adf9bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1633b9ed0adf9bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1633b9ed0adf9bd)]
    fn reference_a1633b9ed0adf9bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1633b9ed0adf9bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7af6f4cb25eea19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7AF6F4CB25EEA19,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_c7af6f4cb25eea19"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7af6f4cb25eea19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7af6f4cb25eea19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7af6f4cb25eea19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7af6f4cb25eea19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7af6f4cb25eea19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7af6f4cb25eea19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7af6f4cb25eea19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7af6f4cb25eea19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7af6f4cb25eea19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7af6f4cb25eea19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7af6f4cb25eea19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7af6f4cb25eea19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7af6f4cb25eea19)]
    fn rust_c7af6f4cb25eea19(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7af6f4cb25eea19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7af6f4cb25eea19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7AF6F4CB25EEA19,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_c7af6f4cb25eea19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7af6f4cb25eea19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7af6f4cb25eea19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7af6f4cb25eea19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7af6f4cb25eea19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7af6f4cb25eea19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7af6f4cb25eea19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7af6f4cb25eea19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7af6f4cb25eea19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7af6f4cb25eea19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7af6f4cb25eea19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7af6f4cb25eea19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7af6f4cb25eea19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7af6f4cb25eea19)]
    fn reference_c7af6f4cb25eea19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7af6f4cb25eea19"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d366fec71f1be397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D366FEC71F1BE397,
        GROUP_NAME,
        "count_rust_int4aaaac6acaaa_a_za_z0_d366fec71f1be397"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d366fec71f1be397)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d366fec71f1be397)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d366fec71f1be397)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d366fec71f1be397)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d366fec71f1be397)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d366fec71f1be397)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d366fec71f1be397)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d366fec71f1be397)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d366fec71f1be397)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d366fec71f1be397)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d366fec71f1be397)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d366fec71f1be397)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d366fec71f1be397)]
    fn rust_d366fec71f1be397(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d366fec71f1be397"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d366fec71f1be397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D366FEC71F1BE397,
        GROUP_NAME,
        "count_rust_int4aaaac6acaaa_a_za_z0_d366fec71f1be397"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d366fec71f1be397)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d366fec71f1be397)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d366fec71f1be397)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d366fec71f1be397)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d366fec71f1be397)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d366fec71f1be397)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d366fec71f1be397)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d366fec71f1be397)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d366fec71f1be397)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d366fec71f1be397)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d366fec71f1be397)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d366fec71f1be397)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d366fec71f1be397)]
    fn reference_d366fec71f1be397(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d366fec71f1be397"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e36ab7b2d22a58c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E36AB7B2D22A58C0,
        GROUP_NAME,
        "count_rust_2101_0_9a_f_e36ab7b2d22a58c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e36ab7b2d22a58c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e36ab7b2d22a58c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e36ab7b2d22a58c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e36ab7b2d22a58c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e36ab7b2d22a58c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e36ab7b2d22a58c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e36ab7b2d22a58c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e36ab7b2d22a58c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e36ab7b2d22a58c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e36ab7b2d22a58c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e36ab7b2d22a58c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e36ab7b2d22a58c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e36ab7b2d22a58c0)]
    fn rust_e36ab7b2d22a58c0(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e36ab7b2d22a58c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e36ab7b2d22a58c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E36AB7B2D22A58C0,
        GROUP_NAME,
        "count_rust_2101_0_9a_f_e36ab7b2d22a58c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e36ab7b2d22a58c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e36ab7b2d22a58c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e36ab7b2d22a58c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e36ab7b2d22a58c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e36ab7b2d22a58c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e36ab7b2d22a58c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e36ab7b2d22a58c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e36ab7b2d22a58c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e36ab7b2d22a58c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e36ab7b2d22a58c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e36ab7b2d22a58c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e36ab7b2d22a58c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e36ab7b2d22a58c0)]
    fn reference_e36ab7b2d22a58c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e36ab7b2d22a58c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f190fe1c7c20e3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F190FE1C7C20E3AE,
        GROUP_NAME,
        "count_rust_1201_0_9a_f_f190fe1c7c20e3ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f190fe1c7c20e3ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f190fe1c7c20e3ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f190fe1c7c20e3ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f190fe1c7c20e3ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f190fe1c7c20e3ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f190fe1c7c20e3ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f190fe1c7c20e3ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f190fe1c7c20e3ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f190fe1c7c20e3ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f190fe1c7c20e3ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f190fe1c7c20e3ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f190fe1c7c20e3ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f190fe1c7c20e3ae)]
    fn rust_f190fe1c7c20e3ae(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f190fe1c7c20e3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f190fe1c7c20e3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F190FE1C7C20E3AE,
        GROUP_NAME,
        "count_rust_1201_0_9a_f_f190fe1c7c20e3ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f190fe1c7c20e3ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f190fe1c7c20e3ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f190fe1c7c20e3ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f190fe1c7c20e3ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f190fe1c7c20e3ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f190fe1c7c20e3ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f190fe1c7c20e3ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f190fe1c7c20e3ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f190fe1c7c20e3ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f190fe1c7c20e3ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f190fe1c7c20e3ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f190fe1c7c20e3ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f190fe1c7c20e3ae)]
    fn reference_f190fe1c7c20e3ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f190fe1c7c20e3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5eb84cd33fe21319(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EB84CD33FE21319,
        GROUP_NAME,
        "count_rust_a_z_4_str_5eb84cd33fe21319"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5eb84cd33fe21319)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5eb84cd33fe21319)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5eb84cd33fe21319)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5eb84cd33fe21319)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5eb84cd33fe21319)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5eb84cd33fe21319)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5eb84cd33fe21319)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5eb84cd33fe21319)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5eb84cd33fe21319)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5eb84cd33fe21319)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5eb84cd33fe21319)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5eb84cd33fe21319)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5eb84cd33fe21319)]
    fn rust_5eb84cd33fe21319(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5eb84cd33fe21319"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5eb84cd33fe21319(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EB84CD33FE21319,
        GROUP_NAME,
        "count_rust_a_z_4_str_5eb84cd33fe21319"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5eb84cd33fe21319)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5eb84cd33fe21319)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5eb84cd33fe21319)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5eb84cd33fe21319)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5eb84cd33fe21319)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5eb84cd33fe21319)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5eb84cd33fe21319)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5eb84cd33fe21319)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5eb84cd33fe21319)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5eb84cd33fe21319)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5eb84cd33fe21319)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5eb84cd33fe21319)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5eb84cd33fe21319)]
    fn reference_5eb84cd33fe21319(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5eb84cd33fe21319"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f57f1bd99a983bdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F57F1BD99A983BDF,
        GROUP_NAME,
        "count_rust_a_z_4_a_f57f1bd99a983bdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f57f1bd99a983bdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f57f1bd99a983bdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f57f1bd99a983bdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f57f1bd99a983bdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f57f1bd99a983bdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f57f1bd99a983bdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f57f1bd99a983bdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f57f1bd99a983bdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f57f1bd99a983bdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f57f1bd99a983bdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f57f1bd99a983bdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f57f1bd99a983bdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f57f1bd99a983bdf)]
    fn rust_f57f1bd99a983bdf(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f57f1bd99a983bdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f57f1bd99a983bdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F57F1BD99A983BDF,
        GROUP_NAME,
        "count_rust_a_z_4_a_f57f1bd99a983bdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f57f1bd99a983bdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f57f1bd99a983bdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f57f1bd99a983bdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f57f1bd99a983bdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f57f1bd99a983bdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f57f1bd99a983bdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f57f1bd99a983bdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f57f1bd99a983bdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f57f1bd99a983bdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f57f1bd99a983bdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f57f1bd99a983bdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f57f1bd99a983bdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f57f1bd99a983bdf)]
    fn reference_f57f1bd99a983bdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f57f1bd99a983bdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8dac56d7644919b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DAC56D7644919B1,
        GROUP_NAME,
        "count_rust_0_9a_z_2_8dac56d7644919b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8dac56d7644919b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8dac56d7644919b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8dac56d7644919b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8dac56d7644919b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8dac56d7644919b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8dac56d7644919b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8dac56d7644919b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8dac56d7644919b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8dac56d7644919b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8dac56d7644919b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8dac56d7644919b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8dac56d7644919b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8dac56d7644919b1)]
    fn rust_8dac56d7644919b1(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8dac56d7644919b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8dac56d7644919b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DAC56D7644919B1,
        GROUP_NAME,
        "count_rust_0_9a_z_2_8dac56d7644919b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8dac56d7644919b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8dac56d7644919b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8dac56d7644919b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8dac56d7644919b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8dac56d7644919b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8dac56d7644919b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8dac56d7644919b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8dac56d7644919b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8dac56d7644919b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8dac56d7644919b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8dac56d7644919b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8dac56d7644919b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8dac56d7644919b1)]
    fn reference_8dac56d7644919b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8dac56d7644919b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5251f9187041b5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5251F9187041B5D,
        GROUP_NAME,
        "count_rust_a_z_4_a_f5251f9187041b5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5251f9187041b5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5251f9187041b5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5251f9187041b5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5251f9187041b5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5251f9187041b5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5251f9187041b5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5251f9187041b5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5251f9187041b5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5251f9187041b5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5251f9187041b5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5251f9187041b5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5251f9187041b5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5251f9187041b5d)]
    fn rust_f5251f9187041b5d(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5251f9187041b5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5251f9187041b5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5251F9187041B5D,
        GROUP_NAME,
        "count_rust_a_z_4_a_f5251f9187041b5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5251f9187041b5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5251f9187041b5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5251f9187041b5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5251f9187041b5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5251f9187041b5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5251f9187041b5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5251f9187041b5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5251f9187041b5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5251f9187041b5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5251f9187041b5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5251f9187041b5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5251f9187041b5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5251f9187041b5d)]
    fn reference_f5251f9187041b5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5251f9187041b5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d8fea19af812d12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D8FEA19AF812D12,
        GROUP_NAME,
        "count_rust_undisclosed_recipients_3d8fea19af812d12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d8fea19af812d12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d8fea19af812d12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d8fea19af812d12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d8fea19af812d12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d8fea19af812d12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d8fea19af812d12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d8fea19af812d12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d8fea19af812d12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d8fea19af812d12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d8fea19af812d12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d8fea19af812d12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d8fea19af812d12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d8fea19af812d12)]
    fn rust_3d8fea19af812d12(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d8fea19af812d12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d8fea19af812d12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D8FEA19AF812D12,
        GROUP_NAME,
        "count_rust_undisclosed_recipients_3d8fea19af812d12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d8fea19af812d12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d8fea19af812d12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d8fea19af812d12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d8fea19af812d12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d8fea19af812d12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d8fea19af812d12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d8fea19af812d12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d8fea19af812d12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d8fea19af812d12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d8fea19af812d12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d8fea19af812d12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d8fea19af812d12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d8fea19af812d12)]
    fn reference_3d8fea19af812d12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d8fea19af812d12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60f91d7869bdfaa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60F91D7869BDFAA1,
        GROUP_NAME,
        "count_rust_a_za_z_hl_60f91d7869bdfaa1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60f91d7869bdfaa1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60f91d7869bdfaa1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60f91d7869bdfaa1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60f91d7869bdfaa1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60f91d7869bdfaa1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60f91d7869bdfaa1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60f91d7869bdfaa1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60f91d7869bdfaa1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60f91d7869bdfaa1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60f91d7869bdfaa1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60f91d7869bdfaa1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60f91d7869bdfaa1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60f91d7869bdfaa1)]
    fn rust_60f91d7869bdfaa1(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60f91d7869bdfaa1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60f91d7869bdfaa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60F91D7869BDFAA1,
        GROUP_NAME,
        "count_rust_a_za_z_hl_60f91d7869bdfaa1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60f91d7869bdfaa1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60f91d7869bdfaa1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60f91d7869bdfaa1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60f91d7869bdfaa1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60f91d7869bdfaa1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60f91d7869bdfaa1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60f91d7869bdfaa1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60f91d7869bdfaa1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60f91d7869bdfaa1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60f91d7869bdfaa1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60f91d7869bdfaa1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60f91d7869bdfaa1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60f91d7869bdfaa1)]
    fn reference_60f91d7869bdfaa1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60f91d7869bdfaa1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f240e954148b4e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F240E954148B4E5,
        GROUP_NAME,
        "count_rust_variable_0_9_9f240e954148b4e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f240e954148b4e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f240e954148b4e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f240e954148b4e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f240e954148b4e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f240e954148b4e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f240e954148b4e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f240e954148b4e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f240e954148b4e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f240e954148b4e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f240e954148b4e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f240e954148b4e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f240e954148b4e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f240e954148b4e5)]
    fn rust_9f240e954148b4e5(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f240e954148b4e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f240e954148b4e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F240E954148B4E5,
        GROUP_NAME,
        "count_rust_variable_0_9_9f240e954148b4e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f240e954148b4e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f240e954148b4e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f240e954148b4e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f240e954148b4e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f240e954148b4e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f240e954148b4e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f240e954148b4e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f240e954148b4e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f240e954148b4e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f240e954148b4e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f240e954148b4e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f240e954148b4e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f240e954148b4e5)]
    fn reference_9f240e954148b4e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f240e954148b4e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bf39ab9c71db784(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BF39AB9C71DB784,
        GROUP_NAME,
        "count_rust_t_void_t_0bf39ab9c71db784"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0bf39ab9c71db784)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bf39ab9c71db784)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bf39ab9c71db784)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bf39ab9c71db784)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bf39ab9c71db784)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bf39ab9c71db784)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bf39ab9c71db784)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bf39ab9c71db784)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bf39ab9c71db784)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bf39ab9c71db784)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bf39ab9c71db784)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bf39ab9c71db784)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bf39ab9c71db784)]
    fn rust_0bf39ab9c71db784(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bf39ab9c71db784"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bf39ab9c71db784(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BF39AB9C71DB784,
        GROUP_NAME,
        "count_rust_t_void_t_0bf39ab9c71db784"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bf39ab9c71db784)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bf39ab9c71db784)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bf39ab9c71db784)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bf39ab9c71db784)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bf39ab9c71db784)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bf39ab9c71db784)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bf39ab9c71db784)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bf39ab9c71db784)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bf39ab9c71db784)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bf39ab9c71db784)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bf39ab9c71db784)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bf39ab9c71db784)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bf39ab9c71db784)]
    fn reference_0bf39ab9c71db784(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bf39ab9c71db784"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39cc530cd5ea9ebb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39CC530CD5EA9EBB,
        GROUP_NAME,
        "count_rust_vboxtraytoolwnd_class_39cc530cd5ea9ebb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39cc530cd5ea9ebb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39cc530cd5ea9ebb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39cc530cd5ea9ebb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39cc530cd5ea9ebb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39cc530cd5ea9ebb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39cc530cd5ea9ebb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39cc530cd5ea9ebb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39cc530cd5ea9ebb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39cc530cd5ea9ebb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39cc530cd5ea9ebb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39cc530cd5ea9ebb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39cc530cd5ea9ebb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39cc530cd5ea9ebb)]
    fn rust_39cc530cd5ea9ebb(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39cc530cd5ea9ebb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39cc530cd5ea9ebb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39CC530CD5EA9EBB,
        GROUP_NAME,
        "count_rust_vboxtraytoolwnd_class_39cc530cd5ea9ebb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39cc530cd5ea9ebb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39cc530cd5ea9ebb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39cc530cd5ea9ebb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39cc530cd5ea9ebb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39cc530cd5ea9ebb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39cc530cd5ea9ebb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39cc530cd5ea9ebb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39cc530cd5ea9ebb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39cc530cd5ea9ebb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39cc530cd5ea9ebb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39cc530cd5ea9ebb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39cc530cd5ea9ebb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39cc530cd5ea9ebb)]
    fn reference_39cc530cd5ea9ebb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39cc530cd5ea9ebb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b530bbd59691f95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B530BBD59691F95,
        GROUP_NAME,
        "count_rust_out_of_the_office_3b530bbd59691f95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b530bbd59691f95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b530bbd59691f95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b530bbd59691f95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b530bbd59691f95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b530bbd59691f95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b530bbd59691f95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b530bbd59691f95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b530bbd59691f95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b530bbd59691f95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b530bbd59691f95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b530bbd59691f95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b530bbd59691f95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b530bbd59691f95)]
    fn rust_3b530bbd59691f95(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b530bbd59691f95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b530bbd59691f95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B530BBD59691F95,
        GROUP_NAME,
        "count_rust_out_of_the_office_3b530bbd59691f95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b530bbd59691f95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b530bbd59691f95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b530bbd59691f95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b530bbd59691f95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b530bbd59691f95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b530bbd59691f95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b530bbd59691f95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b530bbd59691f95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b530bbd59691f95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b530bbd59691f95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b530bbd59691f95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b530bbd59691f95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b530bbd59691f95)]
    fn reference_3b530bbd59691f95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b530bbd59691f95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6730511b39b1cbe8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6730511B39B1CBE8,
        GROUP_NAME,
        "count_rust_confluence_plugins_synchrony_6730511b39b1cbe8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6730511b39b1cbe8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6730511b39b1cbe8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6730511b39b1cbe8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6730511b39b1cbe8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6730511b39b1cbe8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6730511b39b1cbe8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6730511b39b1cbe8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6730511b39b1cbe8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6730511b39b1cbe8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6730511b39b1cbe8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6730511b39b1cbe8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6730511b39b1cbe8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6730511b39b1cbe8)]
    fn rust_6730511b39b1cbe8(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6730511b39b1cbe8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6730511b39b1cbe8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6730511B39B1CBE8,
        GROUP_NAME,
        "count_rust_confluence_plugins_synchrony_6730511b39b1cbe8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6730511b39b1cbe8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6730511b39b1cbe8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6730511b39b1cbe8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6730511b39b1cbe8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6730511b39b1cbe8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6730511b39b1cbe8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6730511b39b1cbe8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6730511b39b1cbe8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6730511b39b1cbe8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6730511b39b1cbe8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6730511b39b1cbe8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6730511b39b1cbe8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6730511b39b1cbe8)]
    fn reference_6730511b39b1cbe8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6730511b39b1cbe8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_967f4b1d09d69c7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_967F4B1D09D69C7C,
        GROUP_NAME,
        "count_rust_zeitwerk_core_ext_kernel_967f4b1d09d69c7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_967f4b1d09d69c7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_967f4b1d09d69c7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_967f4b1d09d69c7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_967f4b1d09d69c7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_967f4b1d09d69c7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_967f4b1d09d69c7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_967f4b1d09d69c7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_967f4b1d09d69c7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_967f4b1d09d69c7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_967f4b1d09d69c7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_967f4b1d09d69c7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_967f4b1d09d69c7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_967f4b1d09d69c7c)]
    fn rust_967f4b1d09d69c7c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_967f4b1d09d69c7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_967f4b1d09d69c7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_967F4B1D09D69C7C,
        GROUP_NAME,
        "count_rust_zeitwerk_core_ext_kernel_967f4b1d09d69c7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_967f4b1d09d69c7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_967f4b1d09d69c7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_967f4b1d09d69c7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_967f4b1d09d69c7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_967f4b1d09d69c7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_967f4b1d09d69c7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_967f4b1d09d69c7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_967f4b1d09d69c7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_967f4b1d09d69c7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_967f4b1d09d69c7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_967f4b1d09d69c7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_967f4b1d09d69c7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_967f4b1d09d69c7c)]
    fn reference_967f4b1d09d69c7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_967f4b1d09d69c7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4708be58c466c17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4708BE58C466C17,
        GROUP_NAME,
        "count_rust_thor_e_build_f4708be58c466c17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4708be58c466c17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4708be58c466c17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4708be58c466c17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4708be58c466c17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4708be58c466c17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4708be58c466c17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4708be58c466c17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4708be58c466c17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4708be58c466c17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4708be58c466c17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4708be58c466c17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4708be58c466c17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4708be58c466c17)]
    fn rust_f4708be58c466c17(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4708be58c466c17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4708be58c466c17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4708BE58C466C17,
        GROUP_NAME,
        "count_rust_thor_e_build_f4708be58c466c17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4708be58c466c17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4708be58c466c17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4708be58c466c17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4708be58c466c17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4708be58c466c17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4708be58c466c17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4708be58c466c17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4708be58c466c17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4708be58c466c17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4708be58c466c17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4708be58c466c17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4708be58c466c17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4708be58c466c17)]
    fn reference_f4708be58c466c17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4708be58c466c17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dbdd328092d7573(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DBDD328092D7573,
        GROUP_NAME,
        "count_rust_fetchall_pdo_fetch_func_2dbdd328092d7573"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dbdd328092d7573)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dbdd328092d7573)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dbdd328092d7573)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dbdd328092d7573)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dbdd328092d7573)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dbdd328092d7573)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dbdd328092d7573)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dbdd328092d7573)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dbdd328092d7573)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dbdd328092d7573)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dbdd328092d7573)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dbdd328092d7573)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dbdd328092d7573)]
    fn rust_2dbdd328092d7573(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dbdd328092d7573"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dbdd328092d7573(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DBDD328092D7573,
        GROUP_NAME,
        "count_rust_fetchall_pdo_fetch_func_2dbdd328092d7573"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dbdd328092d7573)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dbdd328092d7573)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dbdd328092d7573)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dbdd328092d7573)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dbdd328092d7573)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dbdd328092d7573)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dbdd328092d7573)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dbdd328092d7573)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dbdd328092d7573)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dbdd328092d7573)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dbdd328092d7573)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dbdd328092d7573)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dbdd328092d7573)]
    fn reference_2dbdd328092d7573(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dbdd328092d7573"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ab1492714982c76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2AB1492714982C76,
        GROUP_NAME,
        "count_rust_open_fd_x09_x20_2ab1492714982c76"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ab1492714982c76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ab1492714982c76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ab1492714982c76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ab1492714982c76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ab1492714982c76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ab1492714982c76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ab1492714982c76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ab1492714982c76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ab1492714982c76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ab1492714982c76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ab1492714982c76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ab1492714982c76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ab1492714982c76)]
    fn rust_2ab1492714982c76(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ab1492714982c76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ab1492714982c76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2AB1492714982C76,
        GROUP_NAME,
        "count_rust_open_fd_x09_x20_2ab1492714982c76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ab1492714982c76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ab1492714982c76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ab1492714982c76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ab1492714982c76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ab1492714982c76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ab1492714982c76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ab1492714982c76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ab1492714982c76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ab1492714982c76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ab1492714982c76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ab1492714982c76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ab1492714982c76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ab1492714982c76)]
    fn reference_2ab1492714982c76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ab1492714982c76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61332e250c84c420(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61332E250C84C420,
        GROUP_NAME,
        "count_rust_syswrite_fd_x09_x20_61332e250c84c420"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61332e250c84c420)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61332e250c84c420)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61332e250c84c420)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61332e250c84c420)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61332e250c84c420)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61332e250c84c420)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61332e250c84c420)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61332e250c84c420)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61332e250c84c420)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61332e250c84c420)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61332e250c84c420)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61332e250c84c420)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61332e250c84c420)]
    fn rust_61332e250c84c420(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61332e250c84c420"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61332e250c84c420(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61332E250C84C420,
        GROUP_NAME,
        "count_rust_syswrite_fd_x09_x20_61332e250c84c420"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61332e250c84c420)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61332e250c84c420)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61332e250c84c420)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61332e250c84c420)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61332e250c84c420)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61332e250c84c420)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61332e250c84c420)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61332e250c84c420)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61332e250c84c420)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61332e250c84c420)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61332e250c84c420)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61332e250c84c420)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61332e250c84c420)]
    fn reference_61332e250c84c420(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61332e250c84c420"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66c527d86dda748e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66C527D86DDA748E,
        GROUP_NAME,
        "count_rust_syswrite_fd_x09_x20_66c527d86dda748e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66c527d86dda748e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66c527d86dda748e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66c527d86dda748e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66c527d86dda748e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66c527d86dda748e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66c527d86dda748e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66c527d86dda748e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66c527d86dda748e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66c527d86dda748e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66c527d86dda748e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66c527d86dda748e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66c527d86dda748e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66c527d86dda748e)]
    fn rust_66c527d86dda748e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66c527d86dda748e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66c527d86dda748e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66C527D86DDA748E,
        GROUP_NAME,
        "count_rust_syswrite_fd_x09_x20_66c527d86dda748e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66c527d86dda748e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66c527d86dda748e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66c527d86dda748e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66c527d86dda748e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66c527d86dda748e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66c527d86dda748e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66c527d86dda748e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66c527d86dda748e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66c527d86dda748e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66c527d86dda748e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66c527d86dda748e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66c527d86dda748e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66c527d86dda748e)]
    fn reference_66c527d86dda748e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66c527d86dda748e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2fdb50955e53559(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2FDB50955E53559,
        GROUP_NAME,
        "count_rust_syswrite_fd_x09_x20_f2fdb50955e53559"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2fdb50955e53559)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2fdb50955e53559)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2fdb50955e53559)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2fdb50955e53559)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2fdb50955e53559)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2fdb50955e53559)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2fdb50955e53559)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2fdb50955e53559)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2fdb50955e53559)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2fdb50955e53559)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2fdb50955e53559)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2fdb50955e53559)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2fdb50955e53559)]
    fn rust_f2fdb50955e53559(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2fdb50955e53559"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2fdb50955e53559(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2FDB50955E53559,
        GROUP_NAME,
        "count_rust_syswrite_fd_x09_x20_f2fdb50955e53559"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2fdb50955e53559)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2fdb50955e53559)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2fdb50955e53559)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2fdb50955e53559)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2fdb50955e53559)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2fdb50955e53559)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2fdb50955e53559)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2fdb50955e53559)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2fdb50955e53559)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2fdb50955e53559)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2fdb50955e53559)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2fdb50955e53559)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2fdb50955e53559)]
    fn reference_f2fdb50955e53559(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2fdb50955e53559"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8b38c07efd22f59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8B38C07EFD22F59,
        GROUP_NAME,
        "count_rust_0_9_0_9_a8b38c07efd22f59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8b38c07efd22f59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8b38c07efd22f59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8b38c07efd22f59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8b38c07efd22f59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8b38c07efd22f59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8b38c07efd22f59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8b38c07efd22f59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8b38c07efd22f59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8b38c07efd22f59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8b38c07efd22f59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8b38c07efd22f59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8b38c07efd22f59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8b38c07efd22f59)]
    fn rust_a8b38c07efd22f59(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8b38c07efd22f59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8b38c07efd22f59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8B38C07EFD22F59,
        GROUP_NAME,
        "count_rust_0_9_0_9_a8b38c07efd22f59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8b38c07efd22f59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8b38c07efd22f59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8b38c07efd22f59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8b38c07efd22f59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8b38c07efd22f59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8b38c07efd22f59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8b38c07efd22f59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8b38c07efd22f59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8b38c07efd22f59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8b38c07efd22f59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8b38c07efd22f59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8b38c07efd22f59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8b38c07efd22f59)]
    fn reference_a8b38c07efd22f59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8b38c07efd22f59"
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
                criterion::BenchmarkId::new(RUST_3297291F6AB1B971.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3297291f6ab1b971(regime);
                    bencher.iter(|| rust_3297291f6ab1b971(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3297291F6AB1B971.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3297291f6ab1b971(regime);
                    bencher.iter(|| reference_3297291f6ab1b971(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_341E6EAD3EF6F2A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_341e6ead3ef6f2a2(regime);
                    bencher.iter(|| rust_341e6ead3ef6f2a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_341E6EAD3EF6F2A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_341e6ead3ef6f2a2(regime);
                    bencher.iter(|| reference_341e6ead3ef6f2a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_596E4BCFD2BBC900.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_596e4bcfd2bbc900(regime);
                    bencher.iter(|| rust_596e4bcfd2bbc900(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_596E4BCFD2BBC900.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_596e4bcfd2bbc900(regime);
                    bencher.iter(|| reference_596e4bcfd2bbc900(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CE3220BD1BEA7E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ce3220bd1bea7e2(regime);
                    bencher.iter(|| rust_5ce3220bd1bea7e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CE3220BD1BEA7E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ce3220bd1bea7e2(regime);
                    bencher.iter(|| reference_5ce3220bd1bea7e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E68FB513D1BB8EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e68fb513d1bb8ea(regime);
                    bencher.iter(|| rust_5e68fb513d1bb8ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E68FB513D1BB8EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e68fb513d1bb8ea(regime);
                    bencher.iter(|| reference_5e68fb513d1bb8ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A4A82228E7C7927.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a4a82228e7c7927(regime);
                    bencher.iter(|| rust_7a4a82228e7c7927(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A4A82228E7C7927.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a4a82228e7c7927(regime);
                    bencher.iter(|| reference_7a4a82228e7c7927(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D2A3137FCCC3870.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d2a3137fccc3870(regime);
                    bencher.iter(|| rust_7d2a3137fccc3870(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D2A3137FCCC3870.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d2a3137fccc3870(regime);
                    bencher.iter(|| reference_7d2a3137fccc3870(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93F210B8EC9379D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93f210b8ec9379d5(regime);
                    bencher.iter(|| rust_93f210b8ec9379d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93F210B8EC9379D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93f210b8ec9379d5(regime);
                    bencher.iter(|| reference_93f210b8ec9379d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1633B9ED0ADF9BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1633b9ed0adf9bd(regime);
                    bencher.iter(|| rust_a1633b9ed0adf9bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1633B9ED0ADF9BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1633b9ed0adf9bd(regime);
                    bencher.iter(|| reference_a1633b9ed0adf9bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7AF6F4CB25EEA19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7af6f4cb25eea19(regime);
                    bencher.iter(|| rust_c7af6f4cb25eea19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7AF6F4CB25EEA19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7af6f4cb25eea19(regime);
                    bencher.iter(|| reference_c7af6f4cb25eea19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D366FEC71F1BE397.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d366fec71f1be397(regime);
                    bencher.iter(|| rust_d366fec71f1be397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D366FEC71F1BE397.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d366fec71f1be397(regime);
                    bencher.iter(|| reference_d366fec71f1be397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E36AB7B2D22A58C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e36ab7b2d22a58c0(regime);
                    bencher.iter(|| rust_e36ab7b2d22a58c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E36AB7B2D22A58C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e36ab7b2d22a58c0(regime);
                    bencher.iter(|| reference_e36ab7b2d22a58c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F190FE1C7C20E3AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f190fe1c7c20e3ae(regime);
                    bencher.iter(|| rust_f190fe1c7c20e3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F190FE1C7C20E3AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f190fe1c7c20e3ae(regime);
                    bencher.iter(|| reference_f190fe1c7c20e3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EB84CD33FE21319.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5eb84cd33fe21319(regime);
                    bencher.iter(|| rust_5eb84cd33fe21319(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EB84CD33FE21319.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5eb84cd33fe21319(regime);
                    bencher.iter(|| reference_5eb84cd33fe21319(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F57F1BD99A983BDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f57f1bd99a983bdf(regime);
                    bencher.iter(|| rust_f57f1bd99a983bdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F57F1BD99A983BDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f57f1bd99a983bdf(regime);
                    bencher.iter(|| reference_f57f1bd99a983bdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DAC56D7644919B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8dac56d7644919b1(regime);
                    bencher.iter(|| rust_8dac56d7644919b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DAC56D7644919B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8dac56d7644919b1(regime);
                    bencher.iter(|| reference_8dac56d7644919b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5251F9187041B5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5251f9187041b5d(regime);
                    bencher.iter(|| rust_f5251f9187041b5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5251F9187041B5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5251f9187041b5d(regime);
                    bencher.iter(|| reference_f5251f9187041b5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D8FEA19AF812D12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d8fea19af812d12(regime);
                    bencher.iter(|| rust_3d8fea19af812d12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D8FEA19AF812D12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d8fea19af812d12(regime);
                    bencher.iter(|| reference_3d8fea19af812d12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60F91D7869BDFAA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60f91d7869bdfaa1(regime);
                    bencher.iter(|| rust_60f91d7869bdfaa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60F91D7869BDFAA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60f91d7869bdfaa1(regime);
                    bencher.iter(|| reference_60f91d7869bdfaa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F240E954148B4E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f240e954148b4e5(regime);
                    bencher.iter(|| rust_9f240e954148b4e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F240E954148B4E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f240e954148b4e5(regime);
                    bencher.iter(|| reference_9f240e954148b4e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BF39AB9C71DB784.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bf39ab9c71db784(regime);
                    bencher.iter(|| rust_0bf39ab9c71db784(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BF39AB9C71DB784.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bf39ab9c71db784(regime);
                    bencher.iter(|| reference_0bf39ab9c71db784(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39CC530CD5EA9EBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39cc530cd5ea9ebb(regime);
                    bencher.iter(|| rust_39cc530cd5ea9ebb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39CC530CD5EA9EBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39cc530cd5ea9ebb(regime);
                    bencher.iter(|| reference_39cc530cd5ea9ebb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B530BBD59691F95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b530bbd59691f95(regime);
                    bencher.iter(|| rust_3b530bbd59691f95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B530BBD59691F95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b530bbd59691f95(regime);
                    bencher.iter(|| reference_3b530bbd59691f95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6730511B39B1CBE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6730511b39b1cbe8(regime);
                    bencher.iter(|| rust_6730511b39b1cbe8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6730511B39B1CBE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6730511b39b1cbe8(regime);
                    bencher.iter(|| reference_6730511b39b1cbe8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_967F4B1D09D69C7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_967f4b1d09d69c7c(regime);
                    bencher.iter(|| rust_967f4b1d09d69c7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_967F4B1D09D69C7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_967f4b1d09d69c7c(regime);
                    bencher.iter(|| reference_967f4b1d09d69c7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4708BE58C466C17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4708be58c466c17(regime);
                    bencher.iter(|| rust_f4708be58c466c17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4708BE58C466C17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4708be58c466c17(regime);
                    bencher.iter(|| reference_f4708be58c466c17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DBDD328092D7573.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dbdd328092d7573(regime);
                    bencher.iter(|| rust_2dbdd328092d7573(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DBDD328092D7573.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dbdd328092d7573(regime);
                    bencher.iter(|| reference_2dbdd328092d7573(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2AB1492714982C76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ab1492714982c76(regime);
                    bencher.iter(|| rust_2ab1492714982c76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2AB1492714982C76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ab1492714982c76(regime);
                    bencher.iter(|| reference_2ab1492714982c76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61332E250C84C420.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61332e250c84c420(regime);
                    bencher.iter(|| rust_61332e250c84c420(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61332E250C84C420.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61332e250c84c420(regime);
                    bencher.iter(|| reference_61332e250c84c420(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66C527D86DDA748E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66c527d86dda748e(regime);
                    bencher.iter(|| rust_66c527d86dda748e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66C527D86DDA748E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66c527d86dda748e(regime);
                    bencher.iter(|| reference_66c527d86dda748e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2FDB50955E53559.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2fdb50955e53559(regime);
                    bencher.iter(|| rust_f2fdb50955e53559(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2FDB50955E53559.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2fdb50955e53559(regime);
                    bencher.iter(|| reference_f2fdb50955e53559(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8B38C07EFD22F59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8b38c07efd22f59(regime);
                    bencher.iter(|| rust_a8b38c07efd22f59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8B38C07EFD22F59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8b38c07efd22f59(regime);
                    bencher.iter(|| reference_a8b38c07efd22f59(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_3297291F6AB1B971 , REFERENCE_3297291F6AB1B971 , RUST_341E6EAD3EF6F2A2 , REFERENCE_341E6EAD3EF6F2A2 , RUST_596E4BCFD2BBC900 , REFERENCE_596E4BCFD2BBC900 , RUST_5CE3220BD1BEA7E2 , REFERENCE_5CE3220BD1BEA7E2 , RUST_5E68FB513D1BB8EA , REFERENCE_5E68FB513D1BB8EA , RUST_7A4A82228E7C7927 , REFERENCE_7A4A82228E7C7927 , RUST_7D2A3137FCCC3870 , REFERENCE_7D2A3137FCCC3870 , RUST_93F210B8EC9379D5 , REFERENCE_93F210B8EC9379D5 , RUST_A1633B9ED0ADF9BD , REFERENCE_A1633B9ED0ADF9BD , RUST_C7AF6F4CB25EEA19 , REFERENCE_C7AF6F4CB25EEA19 , RUST_D366FEC71F1BE397 , REFERENCE_D366FEC71F1BE397 , RUST_E36AB7B2D22A58C0 , REFERENCE_E36AB7B2D22A58C0 , RUST_F190FE1C7C20E3AE , REFERENCE_F190FE1C7C20E3AE , RUST_5EB84CD33FE21319 , REFERENCE_5EB84CD33FE21319 , RUST_F57F1BD99A983BDF , REFERENCE_F57F1BD99A983BDF , RUST_8DAC56D7644919B1 , REFERENCE_8DAC56D7644919B1 , RUST_F5251F9187041B5D , REFERENCE_F5251F9187041B5D , RUST_3D8FEA19AF812D12 , REFERENCE_3D8FEA19AF812D12 , RUST_60F91D7869BDFAA1 , REFERENCE_60F91D7869BDFAA1 , RUST_9F240E954148B4E5 , REFERENCE_9F240E954148B4E5 , RUST_0BF39AB9C71DB784 , REFERENCE_0BF39AB9C71DB784 , RUST_39CC530CD5EA9EBB , REFERENCE_39CC530CD5EA9EBB , RUST_3B530BBD59691F95 , REFERENCE_3B530BBD59691F95 , RUST_6730511B39B1CBE8 , REFERENCE_6730511B39B1CBE8 , RUST_967F4B1D09D69C7C , REFERENCE_967F4B1D09D69C7C , RUST_F4708BE58C466C17 , REFERENCE_F4708BE58C466C17 , RUST_2DBDD328092D7573 , REFERENCE_2DBDD328092D7573 , RUST_2AB1492714982C76 , REFERENCE_2AB1492714982C76 , RUST_61332E250C84C420 , REFERENCE_61332E250C84C420 , RUST_66C527D86DDA748E , REFERENCE_66C527D86DDA748E , RUST_F2FDB50955E53559 , REFERENCE_F2FDB50955E53559 , RUST_A8B38C07EFD22F59 , REFERENCE_A8B38C07EFD22F59] , } , } ,);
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
