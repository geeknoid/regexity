//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_ascii_000";
regexity::regex!(
    Native0,
    "((?:[0-9]{1,2}\\.){1,3}[0-9]{1,2})",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "((?:[0-9]{1,2}\\.){1,3}[0-9]{1,2})", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "((0(x|X)[0-9a-fA-F]*)|-?(([0-9]+\\.?[0-9]*)|(\\.[0-9]+))((e|E)(\\+|-)?[0-9]+)?)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "((0(x|X)[0-9a-fA-F]*)|-?(([0-9]+\\.?[0-9]*)|(\\.[0-9]+))((e|E)(\\+|-)?[0-9]+)?)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "([0-9]+\\.[0-9]+\\.[0-9])(\\-[a-zA-Z0-9.\\-]+)?(\\+[a-zA-Z0-9.\\-]+)?",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "([0-9]+\\.[0-9]+\\.[0-9])(\\-[a-zA-Z0-9.\\-]+)?(\\+[a-zA-Z0-9.\\-]+)?",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(|([a-zA-Z][a-zA-Z0-9_\\-]*))(,([a-zA-Z][a-zA-Z0-9_\\-]*))*",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(|([a-zA-Z][a-zA-Z0-9_\\-]*))(,([a-zA-Z][a-zA-Z0-9_\\-]*))*",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[oO][0-7]+(?:_[0-7]+)*", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[oO][0-7]+(?:_[0-7]+)*", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "([A-Za-z0-9+\\/]{4}){3,}([A-Za-z0-9+\\/]{2}==|[A-Za-z0-9+\\/]{3}=)?",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "([A-Za-z0-9+\\/]{4}){3,}([A-Za-z0-9+\\/]{2}==|[A-Za-z0-9+\\/]{3}=)?",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "[[:print:]]+ (?: [\\x20\\x09]+ [[:print:]]+ )*",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "[[:print:]]+ (?: [\\x20\\x09]+ [[:print:]]+ )*",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?:[A-Za-z0-9]{4}){2,}(?:[A-Za-z0-9]{2}[AEIMQUYcgkosw048]=|[A-Za-z0-9][AQgw]==)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?:[A-Za-z0-9]{4}){2,}(?:[A-Za-z0-9]{2}[AEIMQUYcgkosw048]=|[A-Za-z0-9][AQgw]==)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "([0-9]{1,3}\\.){3}[0-9]{1,3}", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "([0-9]{1,3}\\.){3}[0-9]{1,3}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[0-9A-F]{2,4}(\\+[0-9A-F]{2,4})?", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[0-9A-F]{2,4}(\\+[0-9A-F]{2,4})?", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[0-9A-F]{4}(\\+[0-9A-F]{4})?", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[0-9A-F]{4}(\\+[0-9A-F]{4})?", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[a-z]{2}(?:[-_][A-Z]{2})?", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[a-z]{2}(?:[-_][A-Z]{2})?", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "([A-Za-z0-9]{4})*([A-Za-z0-9]{2}==|[A-Za-z0-9]{3}=|[A-Za-z0-9]{4})",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "([A-Za-z0-9]{4})*([A-Za-z0-9]{2}==|[A-Za-z0-9]{3}=|[A-Za-z0-9]{4})",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "[ \\t]*\\r?\\n[ \\t]*+\\*[ \\t]*+",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[ \\t]*\\r?\\n[ \\t]*+\\*[ \\t]*+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "-?[0-9]+(,-?[0-9]+)*", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "-?[0-9]+(,-?[0-9]+)*", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\[doc@([a-zA-Z0-9_-]+)(@([a-zA-Z0-9_-]*))?\\]",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\[doc@([a-zA-Z0-9_-]+)(@([a-zA-Z0-9_-]*))?\\]",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\\\A[a-z][a-z0-9_]*(?:::[a-z][a-z0-9_]*)*\\\\z",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\\\A[a-z][a-z0-9_]*(?:::[a-z][a-z0-9_]*)*\\\\z",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "&amp;#[Xx]0*((?:[0-9A-Fa-f]{2})+;)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "&amp;#[Xx]0*((?:[0-9A-Fa-f]{2})+;)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "T[0-9]{1,4}(\\.[0-9]{0,3})?", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "T[0-9]{1,4}(\\.[0-9]{0,3})?", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "array\\(([0-9a-zA-Z_'\\\" ]+,)*([0-9a-zA-Z_'\\\" ]+)\\)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "array\\(([0-9a-zA-Z_'\\\" ]+,)*([0-9a-zA-Z_'\\\" ]+)\\)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\[([0-9a-zA-Z_'\\\" ]+,)*([0-9a-zA-Z_'\\\" ]+)\\]",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\[([0-9a-zA-Z_'\\\" ]+,)*([0-9a-zA-Z_'\\\" ]+)\\]",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\.\\.(/\\.\\.)*(/[0-9]+)*", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\.\\.(/\\.\\.)*(/[0-9]+)*", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "#(?:[\\.,]#+)*0(?:[,\\.][0#]+)*", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "#(?:[\\.,]#+)*0(?:[,\\.][0#]+)*", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\\\A[$]?[a-z][a-z0-9_]*(?:::[a-z][a-z0-9_]*)*\\\\z",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\\\A[$]?[a-z][a-z0-9_]*(?:::[a-z][a-z0-9_]*)*\\\\z",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "<%(?:={1,2}|-|\\#|%)?", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "<%(?:={1,2}|-|\\#|%)?", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(?:%[A-Fa-f0-9]{2})+", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(?:%[A-Fa-f0-9]{2})+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(parseInt\\(_0x([a-f0-9]{2}){2,4}\\(0x[a-f0-9]{1,5}\\)\\)\\/0x[a-f0-9]{1,2}\\)?(\\+|\\*\\()\\-?){6}",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(parseInt\\(_0x([a-f0-9]{2}){2,4}\\(0x[a-f0-9]{1,5}\\)\\)\\/0x[a-f0-9]{1,2}\\)?(\\+|\\*\\()\\-?){6}",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(%u[A-Fa-f0-9]{4}){5}", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(%u[A-Fa-f0-9]{4}){5}", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(<br>\\n*){3,10}", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(<br>\\n*){3,10}", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
static ENTRIES: [support::Entry; 30usize] = [
    support::Entry {
        local: 0usize,
        index: 555usize,
        id: "2514dee949be5e66",
        pattern: "((?:[0-9]{1,2}\\.){1,3}[0-9]{1,2})",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Db/Adapter/Pdo/Mysql.php",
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
        index: 537usize,
        id: "003d68ea9bf9cd34",
        pattern: "((0(x|X)[0-9a-fA-F]*)|-?(([0-9]+\\.?[0-9]*)|(\\.[0-9]+))((e|E)(\\+|-)?[0-9]+)?)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/AnimalLogic/AL_usd_vscode_extension/blob/69b7e01df6446487c2d0c6124ba48aa7b38be686/syntaxes/usd.tmLanguage.json",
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
        index: 2330usize,
        id: "ef729de1fe0860e6",
        pattern: "([0-9]+\\.[0-9]+\\.[0-9])(\\-[a-zA-Z0-9.\\-]+)?(\\+[a-zA-Z0-9.\\-]+)?",
        engine: "W3C XML Schema regex",
        url: "https://github.com/Autodesk/AutomaticComponentToolkit/blob/33422936d34156d0d683e8ab363a8e10b14491c6/Source/ACT.xsd",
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
        index: 3256usize,
        id: "15800b1d91a52f0d",
        pattern: "(|([a-zA-Z][a-zA-Z0-9_\\-]*))(,([a-zA-Z][a-zA-Z0-9_\\-]*))*",
        engine: "W3C XML Schema regex",
        url: "https://github.com/ElevenPaths/FOCA/blob/754453ad7f9579a6021c484d5014a3cd12fd0e35/FOCA/NLog.xsd",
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
        index: 6217usize,
        id: "d78cc7d6d0ba90de",
        pattern: "[oO][0-7]+(?:_[0-7]+)*",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/Lexer/TokenEmulator/ExplicitOctalEmulator.php",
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
        index: 2373usize,
        id: "fd4637c219bfc129",
        pattern: "([A-Za-z0-9+\\/]{4}){3,}([A-Za-z0-9+\\/]{2}==|[A-Za-z0-9+\\/]{3}=)?",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/base64.yar",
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
        index: 5612usize,
        id: "69cfb6d535222ef3",
        pattern: "[[:print:]]+ (?: [\\x20\\x09]+ [[:print:]]+ )*",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tiny.pm",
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
        index: 936usize,
        id: "4c7f9f5c7a617201",
        pattern: "(?:[A-Za-z0-9]{4}){2,}(?:[A-Za-z0-9]{2}[AEIMQUYcgkosw048]=|[A-Za-z0-9][AQgw]==)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/packers/Javascript_exploit_and_obfuscation.yar",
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
        index: 2335usize,
        id: "c609d76653f064d9",
        pattern: "([0-9]{1,3}\\.){3}[0-9]{1,3}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/ip.yar",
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
        index: 5483usize,
        id: "6299fd061b7a1ff4",
        pattern: "[0-9A-F]{2,4}(\\+[0-9A-F]{2,4})?",
        engine: "W3C XML Schema regex",
        url: "https://github.com/gematik/api-telematik/blob/31dd17b7dbe76ba6016318a2dfdd028e63598419/ext/charset.xsd",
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
        index: 5484usize,
        id: "9e77721e4f165a60",
        pattern: "[0-9A-F]{4}(\\+[0-9A-F]{4})?",
        engine: "W3C XML Schema regex",
        url: "https://github.com/gematik/api-telematik/blob/31dd17b7dbe76ba6016318a2dfdd028e63598419/ext/charset.xsd",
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
        index: 6206usize,
        id: "040e39a54a393e56",
        pattern: "[a-z]{2}(?:[-_][A-Z]{2})?",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionview/lib/action_view/template/resolver.rb",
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
        index: 2375usize,
        id: "c3a09d210736b8c1",
        pattern: "([A-Za-z0-9]{4})*([A-Za-z0-9]{2}==|[A-Za-z0-9]{3}=|[A-Za-z0-9]{4})",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/packers/Javascript_exploit_and_obfuscation.yar",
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
        index: 5312usize,
        id: "2de379e719cff72a",
        pattern: "[ \\t]*\\r?\\n[ \\t]*+\\*[ \\t]*+",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Framework/MockObject/Generator/DoubledMethod.php",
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
        index: 935usize,
        id: "1948f392f79d5d48",
        pattern: "(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/regex.rb",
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
        index: 3353usize,
        id: "1e42ea2cf280449a",
        pattern: "-?[0-9]+(,-?[0-9]+)*",
        engine: "W3C XML Schema regex",
        url: "https://github.com/QuantumLeaps/qm/blob/21496ed205c1b1db5bb936a091f435110c156efc/qm7.xsd",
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
        index: 7437usize,
        id: "83615c0fa3ecde74",
        pattern: "\\[doc@([a-zA-Z0-9_-]+)(@([a-zA-Z0-9_-]*))?\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Sanitize.php",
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
        index: 7505usize,
        id: "b2fdc11e804e90ae",
        pattern: "\\\\A[a-z][a-z0-9_]*(?:::[a-z][a-z0-9_]*)*\\\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/pcore.rb",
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
        index: 454usize,
        id: "5906b807258e3870",
        pattern: "&amp;#[Xx]0*((?:[0-9A-Fa-f]{2})+;)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/Utility/Xss.php",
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
        index: 5188usize,
        id: "2bd54ddc0fd6675f",
        pattern: "T[0-9]{1,4}(\\.[0-9]{0,3})?",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Export/NidsSuricataExport.php",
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
        index: 13081usize,
        id: "3d0474b915eaaaf5",
        pattern: "array\\(([0-9a-zA-Z_'\\\" ]+,)*([0-9a-zA-Z_'\\\" ]+)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/PhpVisitor/Reflector/ClassLikeDocblockParser.php",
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
        index: 7342usize,
        id: "b1d383e273fe3f1b",
        pattern: "\\[([0-9a-zA-Z_'\\\" ]+,)*([0-9a-zA-Z_'\\\" ]+)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/PhpVisitor/Reflector/ClassLikeDocblockParser.php",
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
        index: 6699usize,
        id: "a7040eca2ccbc8b0",
        pattern: "\\.\\.(/\\.\\.)*(/[0-9]+)*",
        engine: "W3C XML Schema regex",
        url: "https://github.com/QuantumLeaps/qm/blob/21496ed205c1b1db5bb936a091f435110c156efc/qm7.xsd",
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
        index: 314usize,
        id: "0532b1b4fd97643a",
        pattern: "#(?:[\\.,]#+)*0(?:[,\\.][0#]+)*",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/NumberFormatter.php",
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
        index: 7504usize,
        id: "974d0e94cea57149",
        pattern: "\\\\A[$]?[a-z][a-z0-9_]*(?:::[a-z][a-z0-9_]*)*\\\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/pcore.rb",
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
        index: 4228usize,
        id: "a16b3a7a5299835e",
        pattern: "<%(?:={1,2}|-|\\#|%)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/core_ext/erb/util.rb",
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
        index: 846usize,
        id: "59f27016463e5db1",
        pattern: "(?:%[A-Fa-f0-9]{2})+",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/Requests/src/Iri.php",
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
        index: 3166usize,
        id: "a2c37ca395099e90",
        pattern: "(parseInt\\(_0x([a-f0-9]{2}){2,4}\\(0x[a-f0-9]{1,5}\\)\\)\\/0x[a-f0-9]{1,2}\\)?(\\+|\\*\\()\\-?){6}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_susp_js_obfuscatorio.yar",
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
        index: 523usize,
        id: "e1625470f8eff7f1",
        pattern: "(%u[A-Fa-f0-9]{4}){5}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/cve_rules/CVE-2010-1297.yar",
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
        index: 795usize,
        id: "52834a28e56c24a0",
        pattern: "(<br>\\n*){3,10}",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/email_cook.rb",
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
];
mod measurements {
    use super::*;
    fn setup_native_2514dee949be5e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2514DEE949BE5E66,
        GROUP_NAME,
        "count_pcre_0_9_1_2_2514dee949be5e66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2514dee949be5e66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2514dee949be5e66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2514dee949be5e66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2514dee949be5e66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2514dee949be5e66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2514dee949be5e66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2514dee949be5e66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2514dee949be5e66)]
    #[bench::space_run(args = (8usize), setup = setup_native_2514dee949be5e66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2514dee949be5e66)]
    #[bench::alternating(args = (10usize), setup = setup_native_2514dee949be5e66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2514dee949be5e66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2514dee949be5e66)]
    fn native_2514dee949be5e66(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2514dee949be5e66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2514dee949be5e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2514DEE949BE5E66,
        GROUP_NAME,
        "count_rust_0_9_1_2_2514dee949be5e66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2514dee949be5e66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2514dee949be5e66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2514dee949be5e66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2514dee949be5e66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2514dee949be5e66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2514dee949be5e66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2514dee949be5e66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2514dee949be5e66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2514dee949be5e66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2514dee949be5e66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2514dee949be5e66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2514dee949be5e66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2514dee949be5e66)]
    fn rust_2514dee949be5e66(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2514dee949be5e66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2514dee949be5e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2514DEE949BE5E66,
        GROUP_NAME,
        "count_rust_0_9_1_2_2514dee949be5e66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2514dee949be5e66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2514dee949be5e66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2514dee949be5e66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2514dee949be5e66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2514dee949be5e66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2514dee949be5e66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2514dee949be5e66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2514dee949be5e66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2514dee949be5e66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2514dee949be5e66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2514dee949be5e66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2514dee949be5e66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2514dee949be5e66)]
    fn reference_2514dee949be5e66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2514dee949be5e66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_003d68ea9bf9cd34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_003D68EA9BF9CD34,
        GROUP_NAME,
        "count_pcre_0_x_x_0_003d68ea9bf9cd34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_003d68ea9bf9cd34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_003d68ea9bf9cd34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_003d68ea9bf9cd34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_003d68ea9bf9cd34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_003d68ea9bf9cd34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_003d68ea9bf9cd34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_003d68ea9bf9cd34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_003d68ea9bf9cd34)]
    #[bench::space_run(args = (8usize), setup = setup_native_003d68ea9bf9cd34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_003d68ea9bf9cd34)]
    #[bench::alternating(args = (10usize), setup = setup_native_003d68ea9bf9cd34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_003d68ea9bf9cd34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_003d68ea9bf9cd34)]
    fn native_003d68ea9bf9cd34(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_003d68ea9bf9cd34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_003d68ea9bf9cd34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_003D68EA9BF9CD34,
        GROUP_NAME,
        "count_rust_0_x_x_0_003d68ea9bf9cd34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_003d68ea9bf9cd34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_003d68ea9bf9cd34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_003d68ea9bf9cd34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_003d68ea9bf9cd34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_003d68ea9bf9cd34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_003d68ea9bf9cd34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_003d68ea9bf9cd34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_003d68ea9bf9cd34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_003d68ea9bf9cd34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_003d68ea9bf9cd34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_003d68ea9bf9cd34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_003d68ea9bf9cd34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_003d68ea9bf9cd34)]
    fn rust_003d68ea9bf9cd34(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_003d68ea9bf9cd34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_003d68ea9bf9cd34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_003D68EA9BF9CD34,
        GROUP_NAME,
        "count_rust_0_x_x_0_003d68ea9bf9cd34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_003d68ea9bf9cd34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_003d68ea9bf9cd34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_003d68ea9bf9cd34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_003d68ea9bf9cd34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_003d68ea9bf9cd34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_003d68ea9bf9cd34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_003d68ea9bf9cd34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_003d68ea9bf9cd34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_003d68ea9bf9cd34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_003d68ea9bf9cd34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_003d68ea9bf9cd34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_003d68ea9bf9cd34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_003d68ea9bf9cd34)]
    fn reference_003d68ea9bf9cd34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_003d68ea9bf9cd34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef729de1fe0860e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF729DE1FE0860E6,
        GROUP_NAME,
        "count_pcre_0_9_0_9_ef729de1fe0860e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef729de1fe0860e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef729de1fe0860e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef729de1fe0860e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef729de1fe0860e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef729de1fe0860e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef729de1fe0860e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef729de1fe0860e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef729de1fe0860e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef729de1fe0860e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef729de1fe0860e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef729de1fe0860e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef729de1fe0860e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef729de1fe0860e6)]
    fn native_ef729de1fe0860e6(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef729de1fe0860e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef729de1fe0860e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF729DE1FE0860E6,
        GROUP_NAME,
        "count_rust_0_9_0_9_ef729de1fe0860e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef729de1fe0860e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef729de1fe0860e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef729de1fe0860e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef729de1fe0860e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef729de1fe0860e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef729de1fe0860e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef729de1fe0860e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef729de1fe0860e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef729de1fe0860e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef729de1fe0860e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef729de1fe0860e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef729de1fe0860e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef729de1fe0860e6)]
    fn rust_ef729de1fe0860e6(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef729de1fe0860e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef729de1fe0860e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF729DE1FE0860E6,
        GROUP_NAME,
        "count_rust_0_9_0_9_ef729de1fe0860e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef729de1fe0860e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef729de1fe0860e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef729de1fe0860e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef729de1fe0860e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef729de1fe0860e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef729de1fe0860e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef729de1fe0860e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef729de1fe0860e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef729de1fe0860e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef729de1fe0860e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef729de1fe0860e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef729de1fe0860e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef729de1fe0860e6)]
    fn reference_ef729de1fe0860e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef729de1fe0860e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15800b1d91a52f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15800B1D91A52F0D,
        GROUP_NAME,
        "count_pcre_a_za_z_a_15800b1d91a52f0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15800b1d91a52f0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15800b1d91a52f0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15800b1d91a52f0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15800b1d91a52f0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15800b1d91a52f0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15800b1d91a52f0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15800b1d91a52f0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15800b1d91a52f0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_15800b1d91a52f0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15800b1d91a52f0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_15800b1d91a52f0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15800b1d91a52f0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15800b1d91a52f0d)]
    fn native_15800b1d91a52f0d(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15800b1d91a52f0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15800b1d91a52f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15800B1D91A52F0D,
        GROUP_NAME,
        "count_rust_a_za_z_a_15800b1d91a52f0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15800b1d91a52f0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15800b1d91a52f0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15800b1d91a52f0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15800b1d91a52f0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15800b1d91a52f0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15800b1d91a52f0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15800b1d91a52f0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15800b1d91a52f0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15800b1d91a52f0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15800b1d91a52f0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15800b1d91a52f0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15800b1d91a52f0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15800b1d91a52f0d)]
    fn rust_15800b1d91a52f0d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15800b1d91a52f0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15800b1d91a52f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15800B1D91A52F0D,
        GROUP_NAME,
        "count_rust_a_za_z_a_15800b1d91a52f0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15800b1d91a52f0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15800b1d91a52f0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15800b1d91a52f0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15800b1d91a52f0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15800b1d91a52f0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15800b1d91a52f0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15800b1d91a52f0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15800b1d91a52f0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15800b1d91a52f0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15800b1d91a52f0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15800b1d91a52f0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15800b1d91a52f0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15800b1d91a52f0d)]
    fn reference_15800b1d91a52f0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15800b1d91a52f0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d78cc7d6d0ba90de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D78CC7D6D0BA90DE,
        GROUP_NAME,
        "count_rust_oo_0_7_0_d78cc7d6d0ba90de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d78cc7d6d0ba90de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d78cc7d6d0ba90de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d78cc7d6d0ba90de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d78cc7d6d0ba90de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d78cc7d6d0ba90de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d78cc7d6d0ba90de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d78cc7d6d0ba90de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d78cc7d6d0ba90de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d78cc7d6d0ba90de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d78cc7d6d0ba90de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d78cc7d6d0ba90de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d78cc7d6d0ba90de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d78cc7d6d0ba90de)]
    fn rust_d78cc7d6d0ba90de(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d78cc7d6d0ba90de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d78cc7d6d0ba90de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D78CC7D6D0BA90DE,
        GROUP_NAME,
        "count_rust_oo_0_7_0_d78cc7d6d0ba90de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d78cc7d6d0ba90de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d78cc7d6d0ba90de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d78cc7d6d0ba90de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d78cc7d6d0ba90de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d78cc7d6d0ba90de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d78cc7d6d0ba90de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d78cc7d6d0ba90de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d78cc7d6d0ba90de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d78cc7d6d0ba90de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d78cc7d6d0ba90de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d78cc7d6d0ba90de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d78cc7d6d0ba90de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d78cc7d6d0ba90de)]
    fn reference_d78cc7d6d0ba90de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d78cc7d6d0ba90de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd4637c219bfc129(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD4637C219BFC129,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_fd4637c219bfc129"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd4637c219bfc129)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd4637c219bfc129)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd4637c219bfc129)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd4637c219bfc129)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd4637c219bfc129)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd4637c219bfc129)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd4637c219bfc129)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd4637c219bfc129)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd4637c219bfc129)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd4637c219bfc129)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd4637c219bfc129)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd4637c219bfc129)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd4637c219bfc129)]
    fn native_fd4637c219bfc129(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd4637c219bfc129"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd4637c219bfc129(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD4637C219BFC129,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fd4637c219bfc129"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd4637c219bfc129)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd4637c219bfc129)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd4637c219bfc129)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd4637c219bfc129)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd4637c219bfc129)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd4637c219bfc129)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd4637c219bfc129)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd4637c219bfc129)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd4637c219bfc129)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd4637c219bfc129)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd4637c219bfc129)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd4637c219bfc129)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd4637c219bfc129)]
    fn rust_fd4637c219bfc129(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd4637c219bfc129"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd4637c219bfc129(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD4637C219BFC129,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fd4637c219bfc129"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd4637c219bfc129)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd4637c219bfc129)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd4637c219bfc129)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd4637c219bfc129)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd4637c219bfc129)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd4637c219bfc129)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd4637c219bfc129)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd4637c219bfc129)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd4637c219bfc129)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd4637c219bfc129)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd4637c219bfc129)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd4637c219bfc129)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd4637c219bfc129)]
    fn reference_fd4637c219bfc129(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd4637c219bfc129"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69cfb6d535222ef3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69CFB6D535222EF3,
        GROUP_NAME,
        "count_rust_print_x20_x09_print_69cfb6d535222ef3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69cfb6d535222ef3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69cfb6d535222ef3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69cfb6d535222ef3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69cfb6d535222ef3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69cfb6d535222ef3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69cfb6d535222ef3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69cfb6d535222ef3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69cfb6d535222ef3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69cfb6d535222ef3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69cfb6d535222ef3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69cfb6d535222ef3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69cfb6d535222ef3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69cfb6d535222ef3)]
    fn rust_69cfb6d535222ef3(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69cfb6d535222ef3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69cfb6d535222ef3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69CFB6D535222EF3,
        GROUP_NAME,
        "count_rust_print_x20_x09_print_69cfb6d535222ef3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69cfb6d535222ef3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69cfb6d535222ef3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69cfb6d535222ef3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69cfb6d535222ef3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69cfb6d535222ef3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69cfb6d535222ef3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69cfb6d535222ef3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69cfb6d535222ef3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69cfb6d535222ef3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69cfb6d535222ef3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69cfb6d535222ef3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69cfb6d535222ef3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69cfb6d535222ef3)]
    fn reference_69cfb6d535222ef3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69cfb6d535222ef3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c7f9f5c7a617201(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C7F9F5C7A617201,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4c7f9f5c7a617201"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c7f9f5c7a617201)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c7f9f5c7a617201)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c7f9f5c7a617201)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c7f9f5c7a617201)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c7f9f5c7a617201)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c7f9f5c7a617201)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c7f9f5c7a617201)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c7f9f5c7a617201)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c7f9f5c7a617201)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c7f9f5c7a617201)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c7f9f5c7a617201)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c7f9f5c7a617201)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c7f9f5c7a617201)]
    fn rust_4c7f9f5c7a617201(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c7f9f5c7a617201"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c7f9f5c7a617201(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C7F9F5C7A617201,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4c7f9f5c7a617201"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c7f9f5c7a617201)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c7f9f5c7a617201)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c7f9f5c7a617201)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c7f9f5c7a617201)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c7f9f5c7a617201)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c7f9f5c7a617201)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c7f9f5c7a617201)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c7f9f5c7a617201)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c7f9f5c7a617201)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c7f9f5c7a617201)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c7f9f5c7a617201)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c7f9f5c7a617201)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c7f9f5c7a617201)]
    fn reference_4c7f9f5c7a617201(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c7f9f5c7a617201"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c609d76653f064d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C609D76653F064D9,
        GROUP_NAME,
        "count_pcre_0_9_1_3_c609d76653f064d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c609d76653f064d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c609d76653f064d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c609d76653f064d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c609d76653f064d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c609d76653f064d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c609d76653f064d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c609d76653f064d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c609d76653f064d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_c609d76653f064d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c609d76653f064d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_c609d76653f064d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c609d76653f064d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c609d76653f064d9)]
    fn native_c609d76653f064d9(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c609d76653f064d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c609d76653f064d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C609D76653F064D9,
        GROUP_NAME,
        "count_rust_0_9_1_3_c609d76653f064d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c609d76653f064d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c609d76653f064d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c609d76653f064d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c609d76653f064d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c609d76653f064d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c609d76653f064d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c609d76653f064d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c609d76653f064d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c609d76653f064d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c609d76653f064d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c609d76653f064d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c609d76653f064d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c609d76653f064d9)]
    fn rust_c609d76653f064d9(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c609d76653f064d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c609d76653f064d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C609D76653F064D9,
        GROUP_NAME,
        "count_rust_0_9_1_3_c609d76653f064d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c609d76653f064d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c609d76653f064d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c609d76653f064d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c609d76653f064d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c609d76653f064d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c609d76653f064d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c609d76653f064d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c609d76653f064d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c609d76653f064d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c609d76653f064d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c609d76653f064d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c609d76653f064d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c609d76653f064d9)]
    fn reference_c609d76653f064d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c609d76653f064d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6299fd061b7a1ff4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6299FD061B7A1FF4,
        GROUP_NAME,
        "count_pcre_0_9a_f_2_6299fd061b7a1ff4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6299fd061b7a1ff4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6299fd061b7a1ff4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6299fd061b7a1ff4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6299fd061b7a1ff4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6299fd061b7a1ff4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6299fd061b7a1ff4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6299fd061b7a1ff4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6299fd061b7a1ff4)]
    #[bench::space_run(args = (8usize), setup = setup_native_6299fd061b7a1ff4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6299fd061b7a1ff4)]
    #[bench::alternating(args = (10usize), setup = setup_native_6299fd061b7a1ff4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6299fd061b7a1ff4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6299fd061b7a1ff4)]
    fn native_6299fd061b7a1ff4(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6299fd061b7a1ff4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6299fd061b7a1ff4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6299FD061B7A1FF4,
        GROUP_NAME,
        "count_rust_0_9a_f_2_6299fd061b7a1ff4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6299fd061b7a1ff4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6299fd061b7a1ff4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6299fd061b7a1ff4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6299fd061b7a1ff4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6299fd061b7a1ff4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6299fd061b7a1ff4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6299fd061b7a1ff4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6299fd061b7a1ff4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6299fd061b7a1ff4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6299fd061b7a1ff4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6299fd061b7a1ff4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6299fd061b7a1ff4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6299fd061b7a1ff4)]
    fn rust_6299fd061b7a1ff4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6299fd061b7a1ff4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6299fd061b7a1ff4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6299FD061B7A1FF4,
        GROUP_NAME,
        "count_rust_0_9a_f_2_6299fd061b7a1ff4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6299fd061b7a1ff4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6299fd061b7a1ff4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6299fd061b7a1ff4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6299fd061b7a1ff4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6299fd061b7a1ff4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6299fd061b7a1ff4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6299fd061b7a1ff4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6299fd061b7a1ff4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6299fd061b7a1ff4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6299fd061b7a1ff4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6299fd061b7a1ff4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6299fd061b7a1ff4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6299fd061b7a1ff4)]
    fn reference_6299fd061b7a1ff4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6299fd061b7a1ff4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e77721e4f165a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E77721E4F165A60,
        GROUP_NAME,
        "count_pcre_0_9a_f_4_9e77721e4f165a60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e77721e4f165a60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e77721e4f165a60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e77721e4f165a60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e77721e4f165a60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e77721e4f165a60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e77721e4f165a60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e77721e4f165a60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e77721e4f165a60)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e77721e4f165a60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e77721e4f165a60)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e77721e4f165a60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e77721e4f165a60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e77721e4f165a60)]
    fn native_9e77721e4f165a60(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e77721e4f165a60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e77721e4f165a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E77721E4F165A60,
        GROUP_NAME,
        "count_rust_0_9a_f_4_9e77721e4f165a60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e77721e4f165a60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e77721e4f165a60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e77721e4f165a60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e77721e4f165a60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e77721e4f165a60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e77721e4f165a60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e77721e4f165a60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e77721e4f165a60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e77721e4f165a60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e77721e4f165a60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e77721e4f165a60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e77721e4f165a60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e77721e4f165a60)]
    fn rust_9e77721e4f165a60(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e77721e4f165a60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e77721e4f165a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E77721E4F165A60,
        GROUP_NAME,
        "count_rust_0_9a_f_4_9e77721e4f165a60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e77721e4f165a60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e77721e4f165a60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e77721e4f165a60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e77721e4f165a60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e77721e4f165a60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e77721e4f165a60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e77721e4f165a60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e77721e4f165a60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e77721e4f165a60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e77721e4f165a60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e77721e4f165a60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e77721e4f165a60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e77721e4f165a60)]
    fn reference_9e77721e4f165a60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e77721e4f165a60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_040e39a54a393e56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_040E39A54A393E56,
        GROUP_NAME,
        "count_rust_a_z_2_a_040e39a54a393e56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_040e39a54a393e56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_040e39a54a393e56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_040e39a54a393e56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_040e39a54a393e56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_040e39a54a393e56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_040e39a54a393e56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_040e39a54a393e56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_040e39a54a393e56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_040e39a54a393e56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_040e39a54a393e56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_040e39a54a393e56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_040e39a54a393e56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_040e39a54a393e56)]
    fn rust_040e39a54a393e56(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_040e39a54a393e56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_040e39a54a393e56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_040E39A54A393E56,
        GROUP_NAME,
        "count_rust_a_z_2_a_040e39a54a393e56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_040e39a54a393e56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_040e39a54a393e56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_040e39a54a393e56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_040e39a54a393e56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_040e39a54a393e56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_040e39a54a393e56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_040e39a54a393e56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_040e39a54a393e56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_040e39a54a393e56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_040e39a54a393e56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_040e39a54a393e56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_040e39a54a393e56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_040e39a54a393e56)]
    fn reference_040e39a54a393e56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_040e39a54a393e56"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c3a09d210736b8c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C3A09D210736B8C1,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_c3a09d210736b8c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c3a09d210736b8c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c3a09d210736b8c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c3a09d210736b8c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c3a09d210736b8c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c3a09d210736b8c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c3a09d210736b8c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c3a09d210736b8c1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c3a09d210736b8c1)]
    #[bench::space_run(args = (8usize), setup = setup_native_c3a09d210736b8c1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c3a09d210736b8c1)]
    #[bench::alternating(args = (10usize), setup = setup_native_c3a09d210736b8c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c3a09d210736b8c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c3a09d210736b8c1)]
    fn native_c3a09d210736b8c1(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c3a09d210736b8c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3a09d210736b8c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3A09D210736B8C1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c3a09d210736b8c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3a09d210736b8c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3a09d210736b8c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3a09d210736b8c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3a09d210736b8c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3a09d210736b8c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3a09d210736b8c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3a09d210736b8c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3a09d210736b8c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3a09d210736b8c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3a09d210736b8c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3a09d210736b8c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3a09d210736b8c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3a09d210736b8c1)]
    fn rust_c3a09d210736b8c1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3a09d210736b8c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3a09d210736b8c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3A09D210736B8C1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c3a09d210736b8c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3a09d210736b8c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3a09d210736b8c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3a09d210736b8c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3a09d210736b8c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3a09d210736b8c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3a09d210736b8c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3a09d210736b8c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3a09d210736b8c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3a09d210736b8c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3a09d210736b8c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3a09d210736b8c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3a09d210736b8c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3a09d210736b8c1)]
    fn reference_c3a09d210736b8c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3a09d210736b8c1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2de379e719cff72a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DE379E719CFF72A,
        GROUP_NAME,
        "count_pcre_t_r_n_t_2de379e719cff72a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2de379e719cff72a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2de379e719cff72a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2de379e719cff72a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2de379e719cff72a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2de379e719cff72a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2de379e719cff72a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2de379e719cff72a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2de379e719cff72a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2de379e719cff72a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2de379e719cff72a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2de379e719cff72a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2de379e719cff72a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2de379e719cff72a)]
    fn native_2de379e719cff72a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2de379e719cff72a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2de379e719cff72a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DE379E719CFF72A,
        GROUP_NAME,
        "count_rust_t_r_n_t_2de379e719cff72a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2de379e719cff72a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2de379e719cff72a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2de379e719cff72a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2de379e719cff72a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2de379e719cff72a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2de379e719cff72a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2de379e719cff72a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2de379e719cff72a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2de379e719cff72a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2de379e719cff72a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2de379e719cff72a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2de379e719cff72a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2de379e719cff72a)]
    fn rust_2de379e719cff72a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2de379e719cff72a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2de379e719cff72a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DE379E719CFF72A,
        GROUP_NAME,
        "count_rust_t_r_n_t_2de379e719cff72a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2de379e719cff72a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2de379e719cff72a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2de379e719cff72a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2de379e719cff72a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2de379e719cff72a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2de379e719cff72a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2de379e719cff72a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2de379e719cff72a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2de379e719cff72a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2de379e719cff72a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2de379e719cff72a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2de379e719cff72a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2de379e719cff72a)]
    fn reference_2de379e719cff72a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2de379e719cff72a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1948f392f79d5d48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1948F392F79D5D48,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1948f392f79d5d48"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1948f392f79d5d48)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1948f392f79d5d48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1948f392f79d5d48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1948f392f79d5d48)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1948f392f79d5d48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1948f392f79d5d48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1948f392f79d5d48)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1948f392f79d5d48)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1948f392f79d5d48)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1948f392f79d5d48)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1948f392f79d5d48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1948f392f79d5d48)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1948f392f79d5d48)]
    fn rust_1948f392f79d5d48(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1948f392f79d5d48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1948f392f79d5d48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1948F392F79D5D48,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1948f392f79d5d48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1948f392f79d5d48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1948f392f79d5d48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1948f392f79d5d48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1948f392f79d5d48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1948f392f79d5d48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1948f392f79d5d48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1948f392f79d5d48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1948f392f79d5d48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1948f392f79d5d48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1948f392f79d5d48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1948f392f79d5d48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1948f392f79d5d48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1948f392f79d5d48)]
    fn reference_1948f392f79d5d48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1948f392f79d5d48"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e42ea2cf280449a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E42EA2CF280449A,
        GROUP_NAME,
        "count_pcre_0_9_0_9_1e42ea2cf280449a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e42ea2cf280449a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e42ea2cf280449a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e42ea2cf280449a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e42ea2cf280449a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e42ea2cf280449a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e42ea2cf280449a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e42ea2cf280449a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e42ea2cf280449a)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e42ea2cf280449a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e42ea2cf280449a)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e42ea2cf280449a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e42ea2cf280449a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e42ea2cf280449a)]
    fn native_1e42ea2cf280449a(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e42ea2cf280449a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e42ea2cf280449a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E42EA2CF280449A,
        GROUP_NAME,
        "count_rust_0_9_0_9_1e42ea2cf280449a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e42ea2cf280449a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e42ea2cf280449a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e42ea2cf280449a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e42ea2cf280449a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e42ea2cf280449a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e42ea2cf280449a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e42ea2cf280449a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e42ea2cf280449a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e42ea2cf280449a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e42ea2cf280449a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e42ea2cf280449a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e42ea2cf280449a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e42ea2cf280449a)]
    fn rust_1e42ea2cf280449a(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e42ea2cf280449a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e42ea2cf280449a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E42EA2CF280449A,
        GROUP_NAME,
        "count_rust_0_9_0_9_1e42ea2cf280449a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e42ea2cf280449a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e42ea2cf280449a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e42ea2cf280449a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e42ea2cf280449a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e42ea2cf280449a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e42ea2cf280449a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e42ea2cf280449a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e42ea2cf280449a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e42ea2cf280449a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e42ea2cf280449a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e42ea2cf280449a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e42ea2cf280449a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e42ea2cf280449a)]
    fn reference_1e42ea2cf280449a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e42ea2cf280449a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83615c0fa3ecde74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83615C0FA3ECDE74,
        GROUP_NAME,
        "count_rust_doc_a_za_z0_83615c0fa3ecde74"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83615c0fa3ecde74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83615c0fa3ecde74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83615c0fa3ecde74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83615c0fa3ecde74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83615c0fa3ecde74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83615c0fa3ecde74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83615c0fa3ecde74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83615c0fa3ecde74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83615c0fa3ecde74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83615c0fa3ecde74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83615c0fa3ecde74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83615c0fa3ecde74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83615c0fa3ecde74)]
    fn rust_83615c0fa3ecde74(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83615c0fa3ecde74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83615c0fa3ecde74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83615C0FA3ECDE74,
        GROUP_NAME,
        "count_rust_doc_a_za_z0_83615c0fa3ecde74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83615c0fa3ecde74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83615c0fa3ecde74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83615c0fa3ecde74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83615c0fa3ecde74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83615c0fa3ecde74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83615c0fa3ecde74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83615c0fa3ecde74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83615c0fa3ecde74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83615c0fa3ecde74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83615c0fa3ecde74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83615c0fa3ecde74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83615c0fa3ecde74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83615c0fa3ecde74)]
    fn reference_83615c0fa3ecde74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83615c0fa3ecde74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2fdc11e804e90ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2FDC11E804E90AE,
        GROUP_NAME,
        "count_rust_a_a_z_a_b2fdc11e804e90ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2fdc11e804e90ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2fdc11e804e90ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2fdc11e804e90ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2fdc11e804e90ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2fdc11e804e90ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2fdc11e804e90ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2fdc11e804e90ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2fdc11e804e90ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2fdc11e804e90ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2fdc11e804e90ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2fdc11e804e90ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2fdc11e804e90ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2fdc11e804e90ae)]
    fn rust_b2fdc11e804e90ae(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2fdc11e804e90ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2fdc11e804e90ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2FDC11E804E90AE,
        GROUP_NAME,
        "count_rust_a_a_z_a_b2fdc11e804e90ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2fdc11e804e90ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2fdc11e804e90ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2fdc11e804e90ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2fdc11e804e90ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2fdc11e804e90ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2fdc11e804e90ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2fdc11e804e90ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2fdc11e804e90ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2fdc11e804e90ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2fdc11e804e90ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2fdc11e804e90ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2fdc11e804e90ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2fdc11e804e90ae)]
    fn reference_b2fdc11e804e90ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2fdc11e804e90ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5906b807258e3870(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5906B807258E3870,
        GROUP_NAME,
        "count_rust_amp_xx_0_0_5906b807258e3870"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5906b807258e3870)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5906b807258e3870)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5906b807258e3870)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5906b807258e3870)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5906b807258e3870)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5906b807258e3870)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5906b807258e3870)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5906b807258e3870)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5906b807258e3870)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5906b807258e3870)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5906b807258e3870)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5906b807258e3870)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5906b807258e3870)]
    fn rust_5906b807258e3870(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5906b807258e3870"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5906b807258e3870(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5906B807258E3870,
        GROUP_NAME,
        "count_rust_amp_xx_0_0_5906b807258e3870"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5906b807258e3870)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5906b807258e3870)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5906b807258e3870)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5906b807258e3870)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5906b807258e3870)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5906b807258e3870)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5906b807258e3870)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5906b807258e3870)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5906b807258e3870)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5906b807258e3870)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5906b807258e3870)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5906b807258e3870)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5906b807258e3870)]
    fn reference_5906b807258e3870(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5906b807258e3870"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2bd54ddc0fd6675f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BD54DDC0FD6675F,
        GROUP_NAME,
        "count_pcre_t_0_9_1_2bd54ddc0fd6675f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2bd54ddc0fd6675f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2bd54ddc0fd6675f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2bd54ddc0fd6675f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2bd54ddc0fd6675f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2bd54ddc0fd6675f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2bd54ddc0fd6675f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2bd54ddc0fd6675f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2bd54ddc0fd6675f)]
    #[bench::space_run(args = (8usize), setup = setup_native_2bd54ddc0fd6675f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2bd54ddc0fd6675f)]
    #[bench::alternating(args = (10usize), setup = setup_native_2bd54ddc0fd6675f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2bd54ddc0fd6675f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2bd54ddc0fd6675f)]
    fn native_2bd54ddc0fd6675f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2bd54ddc0fd6675f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bd54ddc0fd6675f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BD54DDC0FD6675F,
        GROUP_NAME,
        "count_rust_t_0_9_1_2bd54ddc0fd6675f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bd54ddc0fd6675f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bd54ddc0fd6675f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bd54ddc0fd6675f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bd54ddc0fd6675f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bd54ddc0fd6675f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bd54ddc0fd6675f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bd54ddc0fd6675f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bd54ddc0fd6675f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bd54ddc0fd6675f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bd54ddc0fd6675f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bd54ddc0fd6675f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bd54ddc0fd6675f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bd54ddc0fd6675f)]
    fn rust_2bd54ddc0fd6675f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bd54ddc0fd6675f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bd54ddc0fd6675f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BD54DDC0FD6675F,
        GROUP_NAME,
        "count_rust_t_0_9_1_2bd54ddc0fd6675f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bd54ddc0fd6675f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bd54ddc0fd6675f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bd54ddc0fd6675f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bd54ddc0fd6675f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bd54ddc0fd6675f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bd54ddc0fd6675f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bd54ddc0fd6675f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bd54ddc0fd6675f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bd54ddc0fd6675f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bd54ddc0fd6675f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bd54ddc0fd6675f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bd54ddc0fd6675f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bd54ddc0fd6675f)]
    fn reference_2bd54ddc0fd6675f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bd54ddc0fd6675f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d0474b915eaaaf5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D0474B915EAAAF5,
        GROUP_NAME,
        "count_rust_array_0_9a_za_3d0474b915eaaaf5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d0474b915eaaaf5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d0474b915eaaaf5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d0474b915eaaaf5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d0474b915eaaaf5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d0474b915eaaaf5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d0474b915eaaaf5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d0474b915eaaaf5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d0474b915eaaaf5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d0474b915eaaaf5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d0474b915eaaaf5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d0474b915eaaaf5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d0474b915eaaaf5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d0474b915eaaaf5)]
    fn rust_3d0474b915eaaaf5(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d0474b915eaaaf5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d0474b915eaaaf5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D0474B915EAAAF5,
        GROUP_NAME,
        "count_rust_array_0_9a_za_3d0474b915eaaaf5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d0474b915eaaaf5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d0474b915eaaaf5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d0474b915eaaaf5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d0474b915eaaaf5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d0474b915eaaaf5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d0474b915eaaaf5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d0474b915eaaaf5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d0474b915eaaaf5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d0474b915eaaaf5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d0474b915eaaaf5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d0474b915eaaaf5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d0474b915eaaaf5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d0474b915eaaaf5)]
    fn reference_3d0474b915eaaaf5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d0474b915eaaaf5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1d383e273fe3f1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1D383E273FE3F1B,
        GROUP_NAME,
        "count_pcre_0_9a_za_z_b1d383e273fe3f1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1d383e273fe3f1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1d383e273fe3f1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1d383e273fe3f1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1d383e273fe3f1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1d383e273fe3f1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1d383e273fe3f1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1d383e273fe3f1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1d383e273fe3f1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1d383e273fe3f1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1d383e273fe3f1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1d383e273fe3f1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1d383e273fe3f1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1d383e273fe3f1b)]
    fn native_b1d383e273fe3f1b(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1d383e273fe3f1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1d383e273fe3f1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1D383E273FE3F1B,
        GROUP_NAME,
        "count_rust_0_9a_za_z_b1d383e273fe3f1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1d383e273fe3f1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1d383e273fe3f1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1d383e273fe3f1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1d383e273fe3f1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1d383e273fe3f1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1d383e273fe3f1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1d383e273fe3f1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1d383e273fe3f1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1d383e273fe3f1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1d383e273fe3f1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1d383e273fe3f1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1d383e273fe3f1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1d383e273fe3f1b)]
    fn rust_b1d383e273fe3f1b(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1d383e273fe3f1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1d383e273fe3f1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1D383E273FE3F1B,
        GROUP_NAME,
        "count_rust_0_9a_za_z_b1d383e273fe3f1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1d383e273fe3f1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1d383e273fe3f1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1d383e273fe3f1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1d383e273fe3f1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1d383e273fe3f1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1d383e273fe3f1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1d383e273fe3f1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1d383e273fe3f1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1d383e273fe3f1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1d383e273fe3f1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1d383e273fe3f1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1d383e273fe3f1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1d383e273fe3f1b)]
    fn reference_b1d383e273fe3f1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1d383e273fe3f1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7040eca2ccbc8b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A7040ECA2CCBC8B0, GROUP_NAME, "count_rust_0_9_a7040eca2ccbc8b0")]
    #[bench::empty(args = (0usize), setup = setup_rust_a7040eca2ccbc8b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7040eca2ccbc8b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7040eca2ccbc8b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7040eca2ccbc8b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7040eca2ccbc8b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7040eca2ccbc8b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7040eca2ccbc8b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7040eca2ccbc8b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7040eca2ccbc8b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7040eca2ccbc8b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7040eca2ccbc8b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7040eca2ccbc8b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7040eca2ccbc8b0)]
    fn rust_a7040eca2ccbc8b0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7040eca2ccbc8b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7040eca2ccbc8b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7040ECA2CCBC8B0,
        GROUP_NAME,
        "count_rust_0_9_a7040eca2ccbc8b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7040eca2ccbc8b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7040eca2ccbc8b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7040eca2ccbc8b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7040eca2ccbc8b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7040eca2ccbc8b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7040eca2ccbc8b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7040eca2ccbc8b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7040eca2ccbc8b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7040eca2ccbc8b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7040eca2ccbc8b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7040eca2ccbc8b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7040eca2ccbc8b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7040eca2ccbc8b0)]
    fn reference_a7040eca2ccbc8b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7040eca2ccbc8b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0532b1b4fd97643a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0532B1B4FD97643A, GROUP_NAME, "count_rust_0_0_0532b1b4fd97643a")]
    #[bench::empty(args = (0usize), setup = setup_rust_0532b1b4fd97643a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0532b1b4fd97643a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0532b1b4fd97643a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0532b1b4fd97643a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0532b1b4fd97643a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0532b1b4fd97643a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0532b1b4fd97643a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0532b1b4fd97643a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0532b1b4fd97643a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0532b1b4fd97643a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0532b1b4fd97643a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0532b1b4fd97643a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0532b1b4fd97643a)]
    fn rust_0532b1b4fd97643a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0532b1b4fd97643a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0532b1b4fd97643a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0532B1B4FD97643A,
        GROUP_NAME,
        "count_rust_0_0_0532b1b4fd97643a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0532b1b4fd97643a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0532b1b4fd97643a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0532b1b4fd97643a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0532b1b4fd97643a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0532b1b4fd97643a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0532b1b4fd97643a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0532b1b4fd97643a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0532b1b4fd97643a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0532b1b4fd97643a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0532b1b4fd97643a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0532b1b4fd97643a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0532b1b4fd97643a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0532b1b4fd97643a)]
    fn reference_0532b1b4fd97643a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0532b1b4fd97643a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_974d0e94cea57149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_974D0E94CEA57149,
        GROUP_NAME,
        "count_rust_a_a_z_a_974d0e94cea57149"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_974d0e94cea57149)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_974d0e94cea57149)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_974d0e94cea57149)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_974d0e94cea57149)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_974d0e94cea57149)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_974d0e94cea57149)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_974d0e94cea57149)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_974d0e94cea57149)]
    #[bench::space_run(args = (8usize), setup = setup_rust_974d0e94cea57149)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_974d0e94cea57149)]
    #[bench::alternating(args = (10usize), setup = setup_rust_974d0e94cea57149)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_974d0e94cea57149)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_974d0e94cea57149)]
    fn rust_974d0e94cea57149(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_974d0e94cea57149"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_974d0e94cea57149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_974D0E94CEA57149,
        GROUP_NAME,
        "count_rust_a_a_z_a_974d0e94cea57149"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_974d0e94cea57149)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_974d0e94cea57149)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_974d0e94cea57149)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_974d0e94cea57149)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_974d0e94cea57149)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_974d0e94cea57149)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_974d0e94cea57149)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_974d0e94cea57149)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_974d0e94cea57149)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_974d0e94cea57149)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_974d0e94cea57149)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_974d0e94cea57149)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_974d0e94cea57149)]
    fn reference_974d0e94cea57149(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_974d0e94cea57149"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a16b3a7a5299835e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A16B3A7A5299835E, GROUP_NAME, "count_rust_1_2_a16b3a7a5299835e")]
    #[bench::empty(args = (0usize), setup = setup_rust_a16b3a7a5299835e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a16b3a7a5299835e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a16b3a7a5299835e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a16b3a7a5299835e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a16b3a7a5299835e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a16b3a7a5299835e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a16b3a7a5299835e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a16b3a7a5299835e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a16b3a7a5299835e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a16b3a7a5299835e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a16b3a7a5299835e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a16b3a7a5299835e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a16b3a7a5299835e)]
    fn rust_a16b3a7a5299835e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a16b3a7a5299835e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a16b3a7a5299835e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A16B3A7A5299835E,
        GROUP_NAME,
        "count_rust_1_2_a16b3a7a5299835e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a16b3a7a5299835e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a16b3a7a5299835e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a16b3a7a5299835e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a16b3a7a5299835e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a16b3a7a5299835e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a16b3a7a5299835e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a16b3a7a5299835e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a16b3a7a5299835e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a16b3a7a5299835e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a16b3a7a5299835e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a16b3a7a5299835e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a16b3a7a5299835e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a16b3a7a5299835e)]
    fn reference_a16b3a7a5299835e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a16b3a7a5299835e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59f27016463e5db1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59F27016463E5DB1,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_59f27016463e5db1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59f27016463e5db1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59f27016463e5db1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59f27016463e5db1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59f27016463e5db1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59f27016463e5db1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59f27016463e5db1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59f27016463e5db1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59f27016463e5db1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59f27016463e5db1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59f27016463e5db1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59f27016463e5db1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59f27016463e5db1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59f27016463e5db1)]
    fn rust_59f27016463e5db1(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59f27016463e5db1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59f27016463e5db1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59F27016463E5DB1,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_59f27016463e5db1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59f27016463e5db1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59f27016463e5db1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59f27016463e5db1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59f27016463e5db1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59f27016463e5db1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59f27016463e5db1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59f27016463e5db1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59f27016463e5db1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59f27016463e5db1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59f27016463e5db1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59f27016463e5db1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59f27016463e5db1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59f27016463e5db1)]
    fn reference_59f27016463e5db1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59f27016463e5db1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2c37ca395099e90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2C37CA395099E90,
        GROUP_NAME,
        "count_pcre_parseint_0x_a_f0_a2c37ca395099e90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2c37ca395099e90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2c37ca395099e90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2c37ca395099e90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2c37ca395099e90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2c37ca395099e90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2c37ca395099e90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2c37ca395099e90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2c37ca395099e90)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2c37ca395099e90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2c37ca395099e90)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2c37ca395099e90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2c37ca395099e90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2c37ca395099e90)]
    fn native_a2c37ca395099e90(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2c37ca395099e90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2c37ca395099e90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2C37CA395099E90,
        GROUP_NAME,
        "count_rust_parseint_0x_a_f0_a2c37ca395099e90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2c37ca395099e90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2c37ca395099e90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2c37ca395099e90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2c37ca395099e90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2c37ca395099e90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2c37ca395099e90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2c37ca395099e90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2c37ca395099e90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2c37ca395099e90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2c37ca395099e90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2c37ca395099e90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2c37ca395099e90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2c37ca395099e90)]
    fn rust_a2c37ca395099e90(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2c37ca395099e90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2c37ca395099e90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2C37CA395099E90,
        GROUP_NAME,
        "count_rust_parseint_0x_a_f0_a2c37ca395099e90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2c37ca395099e90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2c37ca395099e90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2c37ca395099e90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2c37ca395099e90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2c37ca395099e90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2c37ca395099e90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2c37ca395099e90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2c37ca395099e90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2c37ca395099e90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2c37ca395099e90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2c37ca395099e90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2c37ca395099e90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2c37ca395099e90)]
    fn reference_a2c37ca395099e90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2c37ca395099e90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1625470f8eff7f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1625470F8EFF7F1,
        GROUP_NAME,
        "count_rust_u_a_fa_f0_e1625470f8eff7f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1625470f8eff7f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1625470f8eff7f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1625470f8eff7f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1625470f8eff7f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1625470f8eff7f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1625470f8eff7f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1625470f8eff7f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1625470f8eff7f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1625470f8eff7f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1625470f8eff7f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1625470f8eff7f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1625470f8eff7f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1625470f8eff7f1)]
    fn rust_e1625470f8eff7f1(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1625470f8eff7f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1625470f8eff7f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1625470F8EFF7F1,
        GROUP_NAME,
        "count_rust_u_a_fa_f0_e1625470f8eff7f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1625470f8eff7f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1625470f8eff7f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1625470f8eff7f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1625470f8eff7f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1625470f8eff7f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1625470f8eff7f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1625470f8eff7f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1625470f8eff7f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1625470f8eff7f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1625470f8eff7f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1625470f8eff7f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1625470f8eff7f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1625470f8eff7f1)]
    fn reference_e1625470f8eff7f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1625470f8eff7f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52834a28e56c24a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52834A28E56C24A0,
        GROUP_NAME,
        "count_pcre_br_n_3_10_52834a28e56c24a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52834a28e56c24a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52834a28e56c24a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52834a28e56c24a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52834a28e56c24a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52834a28e56c24a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52834a28e56c24a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52834a28e56c24a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52834a28e56c24a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_52834a28e56c24a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52834a28e56c24a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_52834a28e56c24a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52834a28e56c24a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52834a28e56c24a0)]
    fn native_52834a28e56c24a0(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52834a28e56c24a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52834a28e56c24a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52834A28E56C24A0,
        GROUP_NAME,
        "count_rust_br_n_3_10_52834a28e56c24a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52834a28e56c24a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52834a28e56c24a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52834a28e56c24a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52834a28e56c24a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52834a28e56c24a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52834a28e56c24a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52834a28e56c24a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52834a28e56c24a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52834a28e56c24a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52834a28e56c24a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52834a28e56c24a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52834a28e56c24a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52834a28e56c24a0)]
    fn rust_52834a28e56c24a0(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52834a28e56c24a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52834a28e56c24a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52834A28E56C24A0,
        GROUP_NAME,
        "count_rust_br_n_3_10_52834a28e56c24a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52834a28e56c24a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52834a28e56c24a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52834a28e56c24a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52834a28e56c24a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52834a28e56c24a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52834a28e56c24a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52834a28e56c24a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52834a28e56c24a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52834a28e56c24a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52834a28e56c24a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52834a28e56c24a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52834a28e56c24a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52834a28e56c24a0)]
    fn reference_52834a28e56c24a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52834a28e56c24a0"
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
                criterion::BenchmarkId::new(NATIVE_2514DEE949BE5E66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2514dee949be5e66(regime);
                    bencher.iter(|| native_2514dee949be5e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2514DEE949BE5E66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2514dee949be5e66(regime);
                    bencher.iter(|| rust_2514dee949be5e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2514DEE949BE5E66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2514dee949be5e66(regime);
                    bencher.iter(|| reference_2514dee949be5e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_003D68EA9BF9CD34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_003d68ea9bf9cd34(regime);
                    bencher.iter(|| native_003d68ea9bf9cd34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_003D68EA9BF9CD34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_003d68ea9bf9cd34(regime);
                    bencher.iter(|| rust_003d68ea9bf9cd34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_003D68EA9BF9CD34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_003d68ea9bf9cd34(regime);
                    bencher.iter(|| reference_003d68ea9bf9cd34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF729DE1FE0860E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef729de1fe0860e6(regime);
                    bencher.iter(|| native_ef729de1fe0860e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF729DE1FE0860E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef729de1fe0860e6(regime);
                    bencher.iter(|| rust_ef729de1fe0860e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF729DE1FE0860E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef729de1fe0860e6(regime);
                    bencher.iter(|| reference_ef729de1fe0860e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15800B1D91A52F0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15800b1d91a52f0d(regime);
                    bencher.iter(|| native_15800b1d91a52f0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15800B1D91A52F0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15800b1d91a52f0d(regime);
                    bencher.iter(|| rust_15800b1d91a52f0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15800B1D91A52F0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15800b1d91a52f0d(regime);
                    bencher.iter(|| reference_15800b1d91a52f0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D78CC7D6D0BA90DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d78cc7d6d0ba90de(regime);
                    bencher.iter(|| rust_d78cc7d6d0ba90de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D78CC7D6D0BA90DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d78cc7d6d0ba90de(regime);
                    bencher.iter(|| reference_d78cc7d6d0ba90de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD4637C219BFC129.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd4637c219bfc129(regime);
                    bencher.iter(|| native_fd4637c219bfc129(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD4637C219BFC129.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd4637c219bfc129(regime);
                    bencher.iter(|| rust_fd4637c219bfc129(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD4637C219BFC129.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd4637c219bfc129(regime);
                    bencher.iter(|| reference_fd4637c219bfc129(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69CFB6D535222EF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69cfb6d535222ef3(regime);
                    bencher.iter(|| rust_69cfb6d535222ef3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69CFB6D535222EF3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69cfb6d535222ef3(regime);
                    bencher.iter(|| reference_69cfb6d535222ef3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C7F9F5C7A617201.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c7f9f5c7a617201(regime);
                    bencher.iter(|| rust_4c7f9f5c7a617201(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C7F9F5C7A617201.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c7f9f5c7a617201(regime);
                    bencher.iter(|| reference_4c7f9f5c7a617201(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C609D76653F064D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c609d76653f064d9(regime);
                    bencher.iter(|| native_c609d76653f064d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C609D76653F064D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c609d76653f064d9(regime);
                    bencher.iter(|| rust_c609d76653f064d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C609D76653F064D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c609d76653f064d9(regime);
                    bencher.iter(|| reference_c609d76653f064d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6299FD061B7A1FF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6299fd061b7a1ff4(regime);
                    bencher.iter(|| native_6299fd061b7a1ff4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6299FD061B7A1FF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6299fd061b7a1ff4(regime);
                    bencher.iter(|| rust_6299fd061b7a1ff4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6299FD061B7A1FF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6299fd061b7a1ff4(regime);
                    bencher.iter(|| reference_6299fd061b7a1ff4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E77721E4F165A60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e77721e4f165a60(regime);
                    bencher.iter(|| native_9e77721e4f165a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E77721E4F165A60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e77721e4f165a60(regime);
                    bencher.iter(|| rust_9e77721e4f165a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E77721E4F165A60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e77721e4f165a60(regime);
                    bencher.iter(|| reference_9e77721e4f165a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_040E39A54A393E56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_040e39a54a393e56(regime);
                    bencher.iter(|| rust_040e39a54a393e56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_040E39A54A393E56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_040e39a54a393e56(regime);
                    bencher.iter(|| reference_040e39a54a393e56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C3A09D210736B8C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c3a09d210736b8c1(regime);
                    bencher.iter(|| native_c3a09d210736b8c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3A09D210736B8C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3a09d210736b8c1(regime);
                    bencher.iter(|| rust_c3a09d210736b8c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3A09D210736B8C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3a09d210736b8c1(regime);
                    bencher.iter(|| reference_c3a09d210736b8c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DE379E719CFF72A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2de379e719cff72a(regime);
                    bencher.iter(|| native_2de379e719cff72a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DE379E719CFF72A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2de379e719cff72a(regime);
                    bencher.iter(|| rust_2de379e719cff72a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DE379E719CFF72A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2de379e719cff72a(regime);
                    bencher.iter(|| reference_2de379e719cff72a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1948F392F79D5D48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1948f392f79d5d48(regime);
                    bencher.iter(|| rust_1948f392f79d5d48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1948F392F79D5D48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1948f392f79d5d48(regime);
                    bencher.iter(|| reference_1948f392f79d5d48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E42EA2CF280449A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e42ea2cf280449a(regime);
                    bencher.iter(|| native_1e42ea2cf280449a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E42EA2CF280449A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e42ea2cf280449a(regime);
                    bencher.iter(|| rust_1e42ea2cf280449a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E42EA2CF280449A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e42ea2cf280449a(regime);
                    bencher.iter(|| reference_1e42ea2cf280449a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83615C0FA3ECDE74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83615c0fa3ecde74(regime);
                    bencher.iter(|| rust_83615c0fa3ecde74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83615C0FA3ECDE74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83615c0fa3ecde74(regime);
                    bencher.iter(|| reference_83615c0fa3ecde74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2FDC11E804E90AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2fdc11e804e90ae(regime);
                    bencher.iter(|| rust_b2fdc11e804e90ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2FDC11E804E90AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2fdc11e804e90ae(regime);
                    bencher.iter(|| reference_b2fdc11e804e90ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5906B807258E3870.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5906b807258e3870(regime);
                    bencher.iter(|| rust_5906b807258e3870(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5906B807258E3870.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5906b807258e3870(regime);
                    bencher.iter(|| reference_5906b807258e3870(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BD54DDC0FD6675F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2bd54ddc0fd6675f(regime);
                    bencher.iter(|| native_2bd54ddc0fd6675f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BD54DDC0FD6675F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bd54ddc0fd6675f(regime);
                    bencher.iter(|| rust_2bd54ddc0fd6675f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BD54DDC0FD6675F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bd54ddc0fd6675f(regime);
                    bencher.iter(|| reference_2bd54ddc0fd6675f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D0474B915EAAAF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d0474b915eaaaf5(regime);
                    bencher.iter(|| rust_3d0474b915eaaaf5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D0474B915EAAAF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d0474b915eaaaf5(regime);
                    bencher.iter(|| reference_3d0474b915eaaaf5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1D383E273FE3F1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1d383e273fe3f1b(regime);
                    bencher.iter(|| native_b1d383e273fe3f1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1D383E273FE3F1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1d383e273fe3f1b(regime);
                    bencher.iter(|| rust_b1d383e273fe3f1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1D383E273FE3F1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1d383e273fe3f1b(regime);
                    bencher.iter(|| reference_b1d383e273fe3f1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7040ECA2CCBC8B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7040eca2ccbc8b0(regime);
                    bencher.iter(|| rust_a7040eca2ccbc8b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7040ECA2CCBC8B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7040eca2ccbc8b0(regime);
                    bencher.iter(|| reference_a7040eca2ccbc8b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0532B1B4FD97643A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0532b1b4fd97643a(regime);
                    bencher.iter(|| rust_0532b1b4fd97643a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0532B1B4FD97643A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0532b1b4fd97643a(regime);
                    bencher.iter(|| reference_0532b1b4fd97643a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_974D0E94CEA57149.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_974d0e94cea57149(regime);
                    bencher.iter(|| rust_974d0e94cea57149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_974D0E94CEA57149.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_974d0e94cea57149(regime);
                    bencher.iter(|| reference_974d0e94cea57149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A16B3A7A5299835E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a16b3a7a5299835e(regime);
                    bencher.iter(|| rust_a16b3a7a5299835e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A16B3A7A5299835E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a16b3a7a5299835e(regime);
                    bencher.iter(|| reference_a16b3a7a5299835e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59F27016463E5DB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59f27016463e5db1(regime);
                    bencher.iter(|| rust_59f27016463e5db1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59F27016463E5DB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59f27016463e5db1(regime);
                    bencher.iter(|| reference_59f27016463e5db1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2C37CA395099E90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2c37ca395099e90(regime);
                    bencher.iter(|| native_a2c37ca395099e90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2C37CA395099E90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2c37ca395099e90(regime);
                    bencher.iter(|| rust_a2c37ca395099e90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2C37CA395099E90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2c37ca395099e90(regime);
                    bencher.iter(|| reference_a2c37ca395099e90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1625470F8EFF7F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1625470f8eff7f1(regime);
                    bencher.iter(|| rust_e1625470f8eff7f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1625470F8EFF7F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1625470f8eff7f1(regime);
                    bencher.iter(|| reference_e1625470f8eff7f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52834A28E56C24A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52834a28e56c24a0(regime);
                    bencher.iter(|| native_52834a28e56c24a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52834A28E56C24A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52834a28e56c24a0(regime);
                    bencher.iter(|| rust_52834a28e56c24a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52834A28E56C24A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52834a28e56c24a0(regime);
                    bencher.iter(|| reference_52834a28e56c24a0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_2514DEE949BE5E66 , RUST_2514DEE949BE5E66 , REFERENCE_2514DEE949BE5E66 , NATIVE_003D68EA9BF9CD34 , RUST_003D68EA9BF9CD34 , REFERENCE_003D68EA9BF9CD34 , NATIVE_EF729DE1FE0860E6 , RUST_EF729DE1FE0860E6 , REFERENCE_EF729DE1FE0860E6 , NATIVE_15800B1D91A52F0D , RUST_15800B1D91A52F0D , REFERENCE_15800B1D91A52F0D , RUST_D78CC7D6D0BA90DE , REFERENCE_D78CC7D6D0BA90DE , NATIVE_FD4637C219BFC129 , RUST_FD4637C219BFC129 , REFERENCE_FD4637C219BFC129 , RUST_69CFB6D535222EF3 , REFERENCE_69CFB6D535222EF3 , RUST_4C7F9F5C7A617201 , REFERENCE_4C7F9F5C7A617201 , NATIVE_C609D76653F064D9 , RUST_C609D76653F064D9 , REFERENCE_C609D76653F064D9 , NATIVE_6299FD061B7A1FF4 , RUST_6299FD061B7A1FF4 , REFERENCE_6299FD061B7A1FF4 , NATIVE_9E77721E4F165A60 , RUST_9E77721E4F165A60 , REFERENCE_9E77721E4F165A60 , RUST_040E39A54A393E56 , REFERENCE_040E39A54A393E56 , NATIVE_C3A09D210736B8C1 , RUST_C3A09D210736B8C1 , REFERENCE_C3A09D210736B8C1 , NATIVE_2DE379E719CFF72A , RUST_2DE379E719CFF72A , REFERENCE_2DE379E719CFF72A , RUST_1948F392F79D5D48 , REFERENCE_1948F392F79D5D48 , NATIVE_1E42EA2CF280449A , RUST_1E42EA2CF280449A , REFERENCE_1E42EA2CF280449A , RUST_83615C0FA3ECDE74 , REFERENCE_83615C0FA3ECDE74 , RUST_B2FDC11E804E90AE , REFERENCE_B2FDC11E804E90AE , RUST_5906B807258E3870 , REFERENCE_5906B807258E3870 , NATIVE_2BD54DDC0FD6675F , RUST_2BD54DDC0FD6675F , REFERENCE_2BD54DDC0FD6675F , RUST_3D0474B915EAAAF5 , REFERENCE_3D0474B915EAAAF5 , NATIVE_B1D383E273FE3F1B , RUST_B1D383E273FE3F1B , REFERENCE_B1D383E273FE3F1B , RUST_A7040ECA2CCBC8B0 , REFERENCE_A7040ECA2CCBC8B0 , RUST_0532B1B4FD97643A , REFERENCE_0532B1B4FD97643A , RUST_974D0E94CEA57149 , REFERENCE_974D0E94CEA57149 , RUST_A16B3A7A5299835E , REFERENCE_A16B3A7A5299835E , RUST_59F27016463E5DB1 , REFERENCE_59F27016463E5DB1 , NATIVE_A2C37CA395099E90 , RUST_A2C37CA395099E90 , REFERENCE_A2C37CA395099E90 , RUST_E1625470F8EFF7F1 , REFERENCE_E1625470F8EFF7F1 , NATIVE_52834A28E56C24A0 , RUST_52834A28E56C24A0 , REFERENCE_52834A28E56C24A0] , } , } ,);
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
